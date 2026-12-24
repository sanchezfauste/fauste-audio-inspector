//! One pass over a file through every detector.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_decode::{Decoder, OpenError, Outcome, Samples};
use fi_model::{
    EffectiveBits, FrameRange, Headline, Integrity, Level, LossyEvidence, RateWall, Reason,
    SampleFormat, StreamInfo, assess, headline, lossy_origin, upsampled,
};

use crate::thresholds::{
    MIN_ASSESSED_PARTS, MIN_SECONDS, PART_SECONDS, THRESHOLDS_VERSION, TRUST, USUAL_PARTS,
};
use crate::{
    BitCounter, FramingDetector, HoleDetector, Part, PartCutoff, PartFraming, PartHoles, PartWall,
    SpectrumDetector, combine_cutoffs, combine_framing, combine_holes, combine_walls,
};

/// What the analysis of one file showed.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub info: StreamInfo,
    pub outcome: Outcome,
    pub integrity: Integrity,
    pub lossy: LossyEvidence,
    pub lossy_origin: Level,
    pub wall: Option<RateWall>,
    pub upsampled: Level,
    /// `None` for lossy and float audio, and for silence.
    pub bits: Option<EffectiveBits>,
    pub headline: Headline,
    /// What the results cannot rule out (V10).
    pub limits: Vec<Limit>,
    /// What each part showed, in order.
    pub parts: Vec<PartFindings>,
    pub thresholds_version: u32,
}

/// What the detectors showed in one part. `None` where there was too little
/// sound to tell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartFindings {
    pub range: FrameRange,
    pub framing: Option<PartFraming>,
    pub cutoff: Option<PartCutoff>,
    pub wall: Option<PartWall>,
    pub holes: Option<PartHoles>,
}

/// Something the checks cannot see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// High bitrates leave few traces, or none.
    HighBitrateLossy,
    /// A change of sample rate erases codec framing.
    ResampledLossy,
    /// Codecs without a detector.
    NotCoveredCodecs,
    /// Codec framing is not looked for above 48 kHz.
    RateNotCovered,
    /// Gain or dither after padding uses all the bits.
    HiddenPadding,
}

/// Analyses a file. `None` when `cancel` was set; it is read between blocks.
pub fn analyze(path: &Path, cancel: &AtomicBool) -> Result<Option<Report>, OpenError> {
    let mut decoder = Decoder::open(path)?;
    let info = decoder.info().clone();
    // A lossy file is lossy by definition (V7): only its integrity is left
    // to check.
    let lossless = info.codec.is_lossless() == Some(true);
    let mut track = lossless.then(|| Track::new(&info));
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let Some(block) = decoder.next_block() else {
            break;
        };
        if let Some(track) = &mut track {
            track.add(block.start, block.samples);
        }
    }
    let outcome = decoder.finish();
    let integrity = assess(&outcome.checksum, &outcome.faults);
    let findings = match track {
        Some(track) => track.finish(&info, outcome.decoded_frames),
        None => Findings {
            lossy: LossyEvidence::default(),
            lossy_origin: Level::NotAssessed(Reason::LossyFormat),
            wall: None,
            upsampled: Level::NotAssessed(Reason::LossyFormat),
            bits: None,
            parts: Vec::new(),
        },
    };
    Ok(Some(Report {
        limits: limits(&info, &findings),
        headline: headline(
            integrity,
            findings.lossy_origin,
            findings.upsampled,
            findings.bits,
        ),
        info,
        outcome,
        integrity,
        lossy: findings.lossy,
        lossy_origin: findings.lossy_origin,
        wall: findings.wall,
        upsampled: findings.upsampled,
        bits: findings.bits,
        parts: findings.parts,
        thresholds_version: THRESHOLDS_VERSION,
    }))
}

struct Findings {
    lossy: LossyEvidence,
    lossy_origin: Level,
    wall: Option<RateWall>,
    upsampled: Level,
    bits: Option<EffectiveBits>,
    parts: Vec<PartFindings>,
}

fn limits(info: &StreamInfo, findings: &Findings) -> Vec<Limit> {
    let mut limits = Vec::new();
    if findings.lossy_origin == Level::NoIndications {
        limits.extend([
            Limit::HighBitrateLossy,
            Limit::ResampledLossy,
            Limit::NotCoveredCodecs,
        ]);
        if info.sample_rate > FramingDetector::MAX_RATE {
            limits.push(Limit::RateNotCovered);
        }
    }
    if findings
        .bits
        .is_some_and(|bits| bits.stated > 16 && bits.used == bits.stated)
    {
        limits.push(Limit::HiddenPadding);
    }
    limits
}

/// The detectors, and the part being gathered for them.
struct Track {
    framing: FramingDetector,
    spectrum: SpectrumDetector,
    holes: HoleDetector,
    bits: BitCounter,
    /// The only record that grows with the track.
    found: Vec<PartFindings>,
    part: Part,
    /// From the start of one part to the next, in frames.
    step: u64,
}

impl Track {
    fn new(info: &StreamInfo) -> Self {
        let rate = u64::from(info.sample_rate);
        let step = match info.declared_frames {
            Some(frames) => (frames / USUAL_PARTS).min(PART_SECONDS * rate),
            None => PART_SECONDS * rate / 2,
        };
        Self {
            framing: FramingDetector::new(info.sample_rate),
            spectrum: SpectrumDetector::new(info.sample_rate),
            holes: HoleDetector::new(info.sample_rate),
            bits: BitCounter::default(),
            found: Vec::new(),
            part: Part {
                start: 0,
                channels: vec![Vec::new(); usize::from(info.channels)],
            },
            step: step.max(Part::FRAMES as u64),
        }
    }

    fn add(&mut self, start: u64, samples: &Samples) {
        match samples {
            Samples::Int(channels) => {
                self.bits.add(channels);
                self.gather(start, channels, |v| (f64::from(*v) / 2f64.powi(31)) as f32);
            }
            // Invalid samples are a fault, reported apart.
            Samples::Float(channels) => {
                self.gather(start, channels, |v| if v.is_finite() { *v } else { 0.0 });
            }
        }
    }

    fn gather<T>(&mut self, start: u64, channels: &[Vec<T>], convert: impl Fn(&T) -> f32) {
        let frames = channels.first().map_or(0, Vec::len);
        let mut at = 0;
        while at < frames {
            let position = start + at as u64;
            let filled = self.part.channels.first().map_or(0, Vec::len);
            if filled > 0 && self.part.start + filled as u64 != position {
                // Audio is missing in between: begin again after it.
                self.part.channels.iter_mut().for_each(Vec::clear);
                self.part.start = position;
                continue;
            }
            if filled == 0 {
                self.part.start = self.part.start.max(position);
                let wait = (self.part.start - position) as usize;
                if wait > 0 {
                    at += wait.min(frames - at);
                    continue;
                }
            }
            let take = (Part::FRAMES - filled).min(frames - at);
            for (part, channel) in self.part.channels.iter_mut().zip(channels) {
                let new = channel.get(at..at + take).unwrap_or_default();
                part.extend(new.iter().map(&convert));
            }
            at += take;
            if filled + take == Part::FRAMES {
                self.detect();
            }
        }
    }

    /// Runs the detectors on a full part, and moves on to the next.
    fn detect(&mut self) {
        let spectrum = self.spectrum.part(&self.part);
        self.found.push(PartFindings {
            range: self.part.range(),
            framing: self.framing.part(&self.part),
            cutoff: spectrum.cutoff(),
            wall: spectrum.rate_wall(),
            holes: self.holes.part(&self.part),
        });
        self.part.channels.iter_mut().for_each(Vec::clear);
        self.part.start += self.step;
    }

    fn finish(self, info: &StreamInfo, frames: u64) -> Findings {
        let framing = self.each(|part| part.framing);
        let cutoffs = self.each(|part| part.cutoff);
        let walls = self.each(|part| part.wall);
        let lossy = LossyEvidence {
            cutoff: combine_cutoffs(&cutoffs),
            framing: combine_framing(&framing),
            holes: combine_holes(&self.each(|part| part.holes)),
        };
        let wall = combine_walls(&walls);
        let short = frames < MIN_SECONDS * u64::from(info.sample_rate);
        // Finding nothing means something only where there was enough to
        // look at (V8).
        let checked = |level, assessed: usize| match level {
            Level::NoIndications if short => Level::NotAssessed(Reason::TooShort),
            Level::NoIndications if assessed < MIN_ASSESSED_PARTS => {
                Level::NotAssessed(Reason::TooQuiet)
            }
            level => level,
        };
        // Above 48 kHz only the cutoff can be looked for.
        let covered = if info.sample_rate > FramingDetector::MAX_RATE {
            assessed(&cutoffs)
        } else {
            assessed(&framing)
        };
        Findings {
            lossy_origin: checked(lossy_origin(&lossy, &TRUST), covered),
            upsampled: if SpectrumDetector::may_be_raised(info.sample_rate) {
                checked(upsampled(wall.as_ref(), &TRUST), assessed(&walls))
            } else {
                Level::NotAssessed(Reason::RateTooLow)
            },
            bits: match info.format {
                Some(SampleFormat::Int { bits }) => self.bits.effective(bits),
                _ => None,
            },
            lossy,
            wall,
            parts: self.found,
        }
    }

    fn each<T>(&self, of: impl Fn(&PartFindings) -> Option<T>) -> Vec<(FrameRange, Option<T>)> {
        self.found
            .iter()
            .map(|part| (part.range, of(part)))
            .collect()
    }
}

fn assessed<T>(found: &[(FrameRange, Option<T>)]) -> usize {
    found.iter().filter(|(_, part)| part.is_some()).count()
}
