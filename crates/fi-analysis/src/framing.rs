//! D2: codec framing.
//!
//! A lossy encoder transforms the audio in blocks and rounds the lines of
//! each block, most of the weak ones to zero. The same transform, applied to
//! the decoded audio with its blocks in the same place, gives those zeros
//! back; one sample to the side they are gone. So every alignment is tried,
//! and the question is whether one stands out from all others, and whether
//! it is the same along the track.

use std::collections::BTreeMap;
use std::ops::Range;

use fi_dsp::{MP3_LINES, Mdct, Mp3Filterbank, Repetition, kbd, sine, vorbis};
use fi_model::{CodecFamily, FrameRange, Framing, Reason, Share};

use crate::Part;
use crate::part::median;
use crate::thresholds::{
    FRAMING_BAND_HZ, FRAMING_MAX_REPETITION, FRAMING_MIN_LEVEL, FRAMING_MIN_PARTS,
    FRAMING_MIN_SCORE, FRAMING_MIN_SHARE, ROUNDING_NOISE,
};

/// The lines of a long block in AAC and Vorbis.
const LINES: usize = 1024;
/// Blocks added up for each alignment.
const BLOCKS: usize = 8;
/// The repetitions looked for, in samples: from less than one block to most
/// of a part.
const REPETITIONS: Range<usize> = 512..Part::FRAMES / 4 * 3;
/// Vorbis moves its long blocks by multiples of a short one.
const VORBIS_STEP: u64 = 128;

/// The alignment that stands out most in one part.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PartFraming {
    pub family: CodecFamily,
    /// In robust standard deviations over all alignments.
    pub score: f32,
    /// The position of a block in the track, modulo the block length.
    pub alignment: u32,
}

pub struct FramingDetector {
    rate: u32,
    mp3: Mp3Filterbank,
    /// AAC encoders use either of two windows.
    mdcts: [(CodecFamily, Mdct); 3],
    repetition: Repetition,
}

impl FramingDetector {
    /// The highest sample rate these codecs are commonly used at.
    pub const MAX_RATE: u32 = 48_000;
    /// Below this one, the band compared does not fit.
    pub const MIN_RATE: u32 = 32_000;

    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            mp3: Mp3Filterbank::new(),
            mdcts: [
                (CodecFamily::Aac, Mdct::new(&kbd(2 * LINES, 4.0))),
                (CodecFamily::Aac, Mdct::new(&sine(2 * LINES))),
                (CodecFamily::Vorbis, Mdct::new(&vorbis(2 * LINES))),
            ],
            repetition: Repetition::new(Part::FRAMES),
        }
    }

    /// Fails with the reason when the part cannot be assessed.
    pub fn part(&mut self, part: &Part) -> Result<PartFraming, Reason> {
        if !(Self::MIN_RATE..=Self::MAX_RATE).contains(&self.rate) {
            return Err(Reason::RateNotCovered);
        }
        let mut repeating = false;
        let mut best: Option<PartFraming> = None;
        for signal in signals(&part.channels) {
            if self.repeats(&signal) {
                repeating = true;
                continue;
            }
            for (family, levels) in self.levels(&signal) {
                let Some((score, at)) = standout(&levels) else {
                    continue;
                };
                if best.is_none_or(|b| score > b.score) {
                    let block = levels.len() as u64;
                    best = Some(PartFraming {
                        family,
                        score,
                        alignment: ((part.start + at as u64) % block) as u32,
                    });
                }
            }
        }
        best.ok_or_else(|| {
            if repeating {
                Reason::Repeating
            } else {
                part.silence()
            }
        })
    }

    /// Whether the sound is the same some time later: then every block looks
    /// alike, and chance at one alignment adds up. The low frequencies are
    /// left out: they always change slowly.
    fn repeats(&mut self, signal: &[f32]) -> bool {
        let sharp = |w: &[f32]| match w {
            [a, b, c] => a - 2.0 * b + c,
            _ => 0.0,
        };
        let sharp: Vec<f32> = signal.windows(3).map(sharp).collect();
        self.repetition.strongest(&sharp, REPETITIONS) > FRAMING_MAX_REPETITION
    }

    /// For each transform, the mean level of its lines at every alignment.
    fn levels(&mut self, signal: &[f32]) -> Vec<(CodecFamily, Vec<f32>)> {
        let mut all = Vec::new();
        let needed = Mp3Filterbank::span(BLOCKS * MP3_LINES);
        if let Some(input) = signal.get(..needed) {
            let lines = self.lines(MP3_LINES);
            let subbands = lines.start / 18..lines.end / 18;
            let mut levels = vec![0.0; MP3_LINES];
            self.mp3.analyze(input, subbands, |alignment, lines| {
                if let Some(level) = levels.get_mut(alignment % MP3_LINES) {
                    *level += mean_log_level(lines) / BLOCKS as f32;
                }
            });
            all.push((CodecFamily::Mp3, levels));
        }
        let lines = self.lines(LINES);
        let mut out = vec![0.0; LINES];
        for (family, mdct) in &mut self.mdcts {
            if signal.len() < (BLOCKS + 2) * LINES {
                break;
            }
            let mut levels = vec![0.0; LINES];
            let windows = signal.windows(2 * LINES).take(BLOCKS * LINES);
            for (at, window) in windows.enumerate() {
                mdct.transform(window, &mut out);
                let lines = out.get(lines.clone()).unwrap_or_default();
                if let Some(level) = levels.get_mut(at % LINES) {
                    *level += mean_log_level(lines) / BLOCKS as f32;
                }
            }
            all.push((*family, levels));
        }
        all
    }

    fn lines(&self, count: usize) -> Range<usize> {
        let line = |hz: f32| (hz / (self.rate as f32 / 2.0) * count as f32) as usize;
        line(FRAMING_BAND_HZ.0)..line(FRAMING_BAND_HZ.1).min(count)
    }
}

/// The channels, and for stereo what they share and what sets them apart:
/// joint-stereo encoders round those instead.
fn signals(channels: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let scale = 1.0 / ROUNDING_NOISE;
    let mut signals: Vec<Vec<f32>> = channels
        .iter()
        .map(|c| c.iter().map(|v| v * scale).collect())
        .collect();
    if let [left, right] = channels {
        let scale = scale * std::f32::consts::FRAC_1_SQRT_2;
        let pairs = || left.iter().zip(right);
        signals.push(pairs().map(|(l, r)| (l + r) * scale).collect());
        signals.push(pairs().map(|(l, r)| (l - r) * scale).collect());
    }
    signals
}

/// The mean of ln(1 + |line|), in units of rounding noise: rounded-away
/// lines count for almost nothing, however loud the others are.
fn mean_log_level(lines: &[f32]) -> f32 {
    // One logarithm for eight lines; the product stays far inside an f64.
    let sum: f64 = lines
        .chunks(8)
        .map(|c| c.iter().map(|v| f64::from(v.abs()) + 1.0).product::<f64>())
        .map(f64::ln)
        .sum();
    (sum / lines.len().max(1) as f64) as f32
}

/// How far the lowest level lies below the others, and where. `None` when
/// there is not enough sound to tell.
fn standout(levels: &[f32]) -> Option<(f32, usize)> {
    let middle = median(&mut levels.to_vec());
    if middle < FRAMING_MIN_LEVEL {
        return None;
    }
    let mut distances: Vec<f32> = levels.iter().map(|l| (l - middle).abs()).collect();
    let spread = 1.4826 * median(&mut distances);
    if spread < 1e-5 {
        return None;
    }
    let (at, lowest) = levels
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))?;
    // Quantisation shows at a single sample. A dip that its neighbours share
    // comes from the sound, such as a gap between clicks.
    let count = levels.len();
    let neighbours = [count - 2, count - 1, 1, 2]
        .into_iter()
        .filter_map(|d| levels.get((at + d) % count))
        .fold(f32::INFINITY, |a, b| a.min(*b));
    let depth = middle - lowest;
    let sharp = middle - neighbours < depth / 2.0;
    Some((if sharp { depth / spread } else { 0.0 }, at))
}

/// Looks for one alignment along the track.
pub fn combine_framing(parts: &[(FrameRange, Option<PartFraming>)]) -> Option<Framing> {
    let assessed: Vec<(FrameRange, PartFraming)> = parts
        .iter()
        .filter_map(|(r, p)| Some((*r, (*p)?)))
        .collect();
    let mut groups: BTreeMap<(CodecFamily, u64), Vec<(FrameRange, f32)>> = BTreeMap::new();
    for (range, part) in &assessed {
        if part.score >= FRAMING_MIN_SCORE {
            let alignment = match part.family {
                CodecFamily::Vorbis => u64::from(part.alignment) % VORBIS_STEP,
                CodecFamily::Mp3 | CodecFamily::Aac => u64::from(part.alignment),
            };
            let group = groups.entry((part.family, alignment)).or_default();
            // The very same score is the very same audio, as in a loop: it
            // proves nothing new.
            if group.iter().all(|(_, score)| *score != part.score) {
                group.push((*range, part.score));
            }
        }
    }
    let ((family, _), group) = groups.into_iter().max_by_key(|(_, group)| group.len())?;
    let (found, of) = (group.len() as u32, assessed.len() as u32);
    if found < FRAMING_MIN_PARTS || (found as f32) < FRAMING_MIN_SHARE * of as f32 {
        return None;
    }
    let mut scores: Vec<f32> = group.iter().map(|(_, score)| *score).collect();
    Some(Framing {
        family,
        score: median(&mut scores),
        share: Share { parts: found, of },
        ranges: group.iter().map(|(range, _)| *range).collect(),
    })
}
