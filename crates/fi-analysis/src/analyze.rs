//! One pass over a file through every detector.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_decode::{Decoder, OpenError, Outcome, Samples};
use fi_dsp::RipSums;
use fi_model::{
    Codec, Damage, EffectiveBits, FrameRange, Headline, Integrity, Level, LossyEvidence, Mastering,
    RateWall, Reason, SampleFormat, Share, StreamInfo, TrackSums, assess, headline, lossy_origin,
    upsampled,
};

use crate::thresholds::{
    MIN_ASSESSED_PARTS, MIN_SECONDS, PART_SECONDS, THRESHOLDS_VERSION, TRUST, USUAL_PARTS,
};
use crate::{
    BitCounter, DamageDetector, FramingDetector, HoleDetector, MasteringMeter, Part, PartCutoff,
    PartFraming, PartHoles, PartWall, SpectrumDetector, combine_cutoffs, combine_framing,
    combine_holes, combine_walls,
};

/// What the analysis of one file showed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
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
    pub coverage: Coverage,
    /// What each part showed, in order.
    pub parts: Vec<PartFindings>,
    pub thresholds_version: u32,
    /// Damage in the sound. Not looked for in lossy files.
    pub damage: Option<Damage>,
    /// Only for CD audio read without faults.
    pub sums: Option<TrackSums>,
    /// How it was mastered, for lossy files too.
    pub mastering: Mastering,
}

/// How many parts each detector could assess, out of all parts looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Coverage {
    pub framing: Share,
    pub cutoff: Share,
    pub holes: Share,
    pub upsampling: Share,
}

/// What the detectors showed in one part, or why they could not tell.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PartFindings {
    pub range: FrameRange,
    pub framing: Result<PartFraming, Reason>,
    pub cutoff: Result<PartCutoff, Reason>,
    pub wall: Result<PartWall, Reason>,
    /// `None` where no high band had enough sound.
    pub holes: Option<PartHoles>,
}

/// Something the checks cannot see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Limit {
    /// High bitrates leave few traces, or none.
    HighBitrateLossy,
    /// A change of sample rate erases codec framing.
    ResampledLossy,
    /// Codecs without a detector.
    NotCoveredCodecs,
    /// Codec framing is not looked for above 48 kHz.
    FramingNotCovered,
    /// Gain or dither after padding uses all the bits.
    HiddenPadding,
    /// A gentle filter, or a source without high frequencies, leaves no wall.
    GentleUpsampling,
    /// The noise of DSD hides what else there is up there.
    DsdNoise,
    /// DSD made from audio of a high rate leaves no wall.
    DsdSource,
}

/// Analyses a file. `None` when `cancel` was set; it is read between blocks.
pub fn analyze(path: &Path, cancel: &AtomicBool) -> Result<Option<Report>, OpenError> {
    let mut decoder = Decoder::open(path)?;
    let info = decoder.info().clone();
    // A lossy file is lossy by definition (V7): only its integrity is left
    // to check.
    let lossless = info.codec.is_lossless() == Some(true);
    let mut track = lossless.then(|| Track::new(&info));
    let channels = usize::from(info.channels);
    let mut damage = lossless.then(|| DamageDetector::new(info.sample_rate, channels));
    let mut mastering = MasteringMeter::new(info.sample_rate, channels);
    let mut sums = is_cd_audio(&info).then(RipSums::default);
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let Some(block) = decoder.next_block() else {
            break;
        };
        if let (Some(sums), Samples::Int(channels)) = (&mut sums, block.samples)
            && let [left, right] = channels.as_slice()
        {
            for (left, right) in left.iter().zip(right) {
                sums.add([left, right].map(|sample| (sample >> 16) as i16));
            }
        }
        mastering.add(block.start, block.samples);
        if let Some(damage) = &mut damage {
            damage.add(block.start, block.samples);
        }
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
    let sums = sums.filter(|_| outcome.faults.is_empty() && outcome.decoded_frames > 0);
    Ok(Some(Report {
        damage: damage.map(DamageDetector::finish),
        mastering: mastering.finish(),
        sums: sums.map(RipSums::finish),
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
        coverage: coverage(&findings.parts),
        parts: findings.parts,
        thresholds_version: THRESHOLDS_VERSION,
    }))
}

/// What a CD holds, and so a log speaks of.
fn is_cd_audio(info: &StreamInfo) -> bool {
    info.codec.is_lossless() == Some(true)
        && info.sample_rate == 44_100
        && info.channels == 2
        && info.format == Some(SampleFormat::Int { bits: 16 })
}

fn coverage(parts: &[PartFindings]) -> Coverage {
    let share = |assessed: &dyn Fn(&PartFindings) -> bool| Share {
        parts: parts.iter().filter(|part| assessed(part)).count() as u32,
        of: parts.len() as u32,
    };
    Coverage {
        framing: share(&|part| part.framing.is_ok()),
        cutoff: share(&|part| part.cutoff.is_ok()),
        holes: share(&|part| part.holes.is_some()),
        upsampling: share(&|part| part.wall.is_ok()),
    }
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
            limits.push(Limit::FramingNotCovered);
        }
    }
    if findings
        .bits
        .is_some_and(|bits| bits.stated > 16 && bits.used == bits.stated)
    {
        limits.push(Limit::HiddenPadding);
    }
    let is_dsd = matches!(info.codec, Codec::Dsd { .. });
    if findings.upsampled == Level::NoIndications {
        limits.push(if is_dsd {
            Limit::DsdSource
        } else {
            Limit::GentleUpsampling
        });
    }
    if is_dsd {
        limits.push(Limit::DsdNoise);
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
    /// The step may grow up to this. It does when the length is unknown.
    last_step: u64,
}

impl Track {
    fn new(info: &StreamInfo) -> Self {
        let rate = u64::from(info.sample_rate);
        let step = match info.declared_frames {
            Some(frames) => (frames / USUAL_PARTS).min(PART_SECONDS * rate),
            None => 0,
        };
        let step = step.max(Part::FRAMES as u64);
        Self {
            framing: FramingDetector::new(info.sample_rate),
            spectrum: match info.codec {
                Codec::Dsd { .. } => SpectrumDetector::for_dsd(info.sample_rate),
                _ => SpectrumDetector::new(info.sample_rate),
            },
            holes: HoleDetector::new(info.sample_rate),
            bits: BitCounter::default(),
            found: Vec::new(),
            part: Part {
                start: 0,
                channels: vec![Vec::new(); usize::from(info.channels)],
            },
            step,
            last_step: match info.declared_frames {
                Some(_) => step,
                None => PART_SECONDS * rate,
            },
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
        if self.step < self.last_step && self.found.len() as u64 == 2 * USUAL_PARTS {
            // The track is longer than it seemed: keep every other part, and
            // go on at that distance.
            let mut nth = 0;
            self.found.retain(|_| {
                nth += 1;
                nth % 2 == 1
            });
            self.step *= 2;
        }
        let last = self.found.last().map_or(0, |part| part.range.start);
        self.part.channels.iter_mut().for_each(Vec::clear);
        self.part.start = last + self.step;
    }

    fn finish(self, info: &StreamInfo, frames: u64) -> Findings {
        let framing = self.each(|part| part.framing.ok());
        let cutoffs = self.each(|part| part.cutoff.ok());
        let walls = self.each(|part| part.wall.ok());
        let lossy = LossyEvidence {
            cutoff: combine_cutoffs(&cutoffs),
            framing: combine_framing(&framing),
            holes: combine_holes(&self.each(|part| part.holes)),
        };
        let wall = combine_walls(&walls);
        let frames = info.declared_frames.unwrap_or(0).max(frames);
        let short = frames < MIN_SECONDS * u64::from(info.sample_rate);
        // A result means something only where there was enough to look at
        // (V8). What was found stays in the report as evidence.
        let checked = |level, reasons: Vec<Option<Reason>>| {
            let assessed = reasons.iter().filter(|r| r.is_none()).count();
            if short {
                Level::NotAssessed(Reason::TooShort)
            } else if reasons.contains(&Some(Reason::RateNotCovered)) {
                Level::NotAssessed(Reason::RateNotCovered)
            } else if reasons.len() < MIN_ASSESSED_PARTS {
                Level::NotAssessed(Reason::TooDamaged)
            } else if assessed < MIN_ASSESSED_PARTS {
                Level::NotAssessed(most_common(&reasons))
            } else {
                level
            }
        };
        // Above 48 kHz only the cutoff can be looked for.
        let high = info.sample_rate > FramingDetector::MAX_RATE;
        let lossy_reasons = self.found.iter().map(|part| {
            if high {
                part.cutoff.err()
            } else {
                part.framing.err()
            }
        });
        let wall_reasons = self.found.iter().map(|part| part.wall.err());
        Findings {
            lossy_origin: checked(lossy_origin(&lossy, &TRUST), lossy_reasons.collect()),
            upsampled: if SpectrumDetector::may_be_raised(info.sample_rate) {
                checked(
                    upsampled(wall.as_ref(), &TRUST, &info.codec),
                    wall_reasons.collect(),
                )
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

/// Why most of the parts that could not be assessed were not.
fn most_common(reasons: &[Option<Reason>]) -> Reason {
    let given = || reasons.iter().flatten();
    given()
        .max_by_key(|reason| given().filter(|other| other == reason).count())
        .copied()
        .unwrap_or(Reason::TooQuiet)
}
