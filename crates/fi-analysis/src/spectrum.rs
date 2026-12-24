//! D1 and D4: where the sound stops, in the mean spectrum of a part.

use fi_dsp::PowerSpectrum;
use fi_model::{Cutoff, FrameRange, RateWall, Reason, Share};

use crate::Part;
use crate::part::median;
use crate::thresholds::{
    CUTOFF_MAX_HZ, CUTOFF_MIN_HZ, CUTOFF_MIN_PARTS, CUTOFF_MIN_SHARE, CUTOFF_MIN_SOUND_DB,
    CUTOFF_SPREAD_HZ, DSD_QUIET_HZ, EMPTY_MAX_DB, RATE_WALL_REACH, ROUNDING_NOISE, WALL_DROP_DB,
    WALL_RISE_DB,
};

const LEN: usize = 4096;
/// The sides of a wall: this far from it, and this wide.
const GAP_HZ: f32 = 150.0;
const SIDE_HZ: f32 = 400.0;
/// The rates a file may have been raised from.
const SOURCE_RATES: [u32; 4] = [44_100, 48_000, 88_200, 96_000];

pub struct SpectrumDetector {
    rate: u32,
    spectrum: PowerSpectrum,
    quiet_reach: f32,
}

/// The mean spectrum of a part, in dB over the noise of rounding to 16 bits.
#[derive(Debug, Clone)]
pub struct PartSpectrum {
    rate: u32,
    /// Running sum, so that the mean of any band takes two lookups.
    sums: Vec<f32>,
    bin_hz: f32,
    /// Why there may be no sound in a band.
    silence: Reason,
    /// How far above a wall it has to stay quiet.
    quiet_reach: f32,
}

/// The steepest fall of the level in a part.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PartCutoff {
    pub hz: f32,
    pub drop_db: f32,
}

/// Whether the sound of a part stops at the highest frequency of a lower
/// rate.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PartWall {
    None,
    At {
        source_rate: u32,
        /// The loudest band above the wall, in dB over the noise of rounding
        /// to 16 bits.
        above_db: f32,
    },
}

impl SpectrumDetector {
    /// Whether a file at this rate can have been raised from a lower one.
    pub fn may_be_raised(rate: u32) -> bool {
        SOURCE_RATES.iter().any(|source| *source < rate)
    }

    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            spectrum: PowerSpectrum::new(LEN),
            quiet_reach: f32::INFINITY,
        }
    }

    /// For audio converted from DSD, whose own noise rises above the sound.
    /// A wall need only be quiet right above it.
    pub fn for_dsd(rate: u32) -> Self {
        Self {
            quiet_reach: DSD_QUIET_HZ,
            ..Self::new(rate)
        }
    }

    pub fn part(&mut self, part: &Part) -> PartSpectrum {
        let mut power = vec![0.0f32; self.spectrum.bins()];
        let mut frames = 0;
        for frame in part.channels.iter().flat_map(|c| c.as_chunks::<LEN>().0) {
            self.spectrum.add(frame, &mut power);
            frames += 1;
        }
        // White noise through a Hann window, as `PowerSpectrum` scales it.
        let floor = 6.0 * ROUNDING_NOISE * ROUNDING_NOISE / LEN as f32 * frames.max(1) as f32;
        let mut sum = 0.0;
        let levels = power.iter().map(|p| 10.0 * (p / floor + 1e-3).log10());
        let sums = std::iter::once(0.0)
            .chain(levels.map(|db| {
                sum += db;
                sum
            }))
            .collect();
        PartSpectrum {
            rate: self.rate,
            sums,
            bin_hz: self.rate as f32 / LEN as f32,
            silence: part.silence(),
            quiet_reach: self.quiet_reach,
        }
    }
}

impl PartSpectrum {
    /// The mean level of a band. Averaging dB instead of power keeps a
    /// single tone from passing for a band with sound.
    fn level(&self, from_hz: f32, to_hz: f32) -> f32 {
        let last = self.sums.len().saturating_sub(1);
        let from = ((from_hz / self.bin_hz) as usize).min(last.saturating_sub(1));
        let to = ((to_hz / self.bin_hz) as usize).clamp(from + 1, last.max(from + 1));
        match (self.sums.get(from), self.sums.get(to)) {
            (Some(a), Some(b)) => (b - a) / (to - from) as f32,
            _ => 0.0,
        }
    }

    fn below(&self, hz: f32) -> f32 {
        self.level(hz - GAP_HZ - SIDE_HZ, hz - GAP_HZ)
    }

    fn above(&self, hz: f32) -> f32 {
        self.level(hz + GAP_HZ, hz + GAP_HZ + SIDE_HZ)
    }

    fn top(&self) -> f32 {
        self.rate as f32 / 2.0
    }

    /// The loudest band from `hz` up, as far as it has to be quiet.
    fn highest_from(&self, hz: f32) -> f32 {
        let to_hz = self.top().min(hz + self.quiet_reach);
        let steps = ((to_hz - hz) / SIDE_HZ) as usize;
        (0..steps)
            .map(|n| hz + n as f32 * SIDE_HZ)
            .map(|from| self.level(from, from + SIDE_HZ))
            .fold(f32::MIN, f32::max)
    }

    /// The steepest fall between two frequencies, if nothing rises again
    /// after it.
    fn steepest(&self, from_hz: f32, to_hz: f32) -> Option<PartCutoff> {
        let to_hz = to_hz.min(self.top() - GAP_HZ - SIDE_HZ);
        let steps = ((to_hz - from_hz) / self.bin_hz).max(0.0) as usize;
        let fall = |n| {
            let hz = from_hz + n as f32 * self.bin_hz;
            PartCutoff {
                hz,
                drop_db: self.below(hz) - self.above(hz),
            }
        };
        let wall = (0..=steps)
            .map(fall)
            .max_by(|a, b| a.drop_db.total_cmp(&b.drop_db))?;
        let quiet = self.above(wall.hz) + WALL_RISE_DB;
        let stays_quiet = self.highest_from(wall.hz + GAP_HZ) <= quiet;
        stays_quiet.then_some(wall)
    }

    /// Fails with the reason when there is too little sound to see where it
    /// stops.
    pub fn cutoff(&self) -> Result<PartCutoff, Reason> {
        let sound = self.level(CUTOFF_MIN_HZ - 2_000.0, CUTOFF_MIN_HZ);
        if sound < CUTOFF_MIN_SOUND_DB {
            return Err(self.silence);
        }
        let none = PartCutoff {
            hz: self.top(),
            drop_db: 0.0,
        };
        Ok(self.steepest(CUTOFF_MIN_HZ, self.top()).unwrap_or(none))
    }

    /// Fails with the reason when there is too little sound below the highest
    /// frequency of every lower rate.
    pub fn rate_wall(&self) -> Result<PartWall, Reason> {
        let mut result = Err(self.silence);
        for source_rate in SOURCE_RATES.into_iter().filter(|r| *r < self.rate) {
            let top = source_rate as f32 / 2.0;
            let (from, to) = (top * RATE_WALL_REACH.0, top * RATE_WALL_REACH.1);
            let reach = from..=to;
            if self.level(from - 2_000.0, from) < CUTOFF_MIN_SOUND_DB {
                continue;
            }
            // A wall just outside also makes the level fall at the edge, so
            // the steepest place is looked for in a wider band.
            match self.steepest(from - 2_000.0, to + 1_000.0) {
                Some(wall) if wall.drop_db >= WALL_DROP_DB && reach.contains(&wall.hz) => {
                    return Ok(PartWall::At {
                        source_rate,
                        above_db: self.highest_from(wall.hz + GAP_HZ + SIDE_HZ),
                    });
                }
                _ => result = Ok(PartWall::None),
            }
        }
        result
    }
}

/// Looks for a wall at the same frequency along the track.
pub fn combine_cutoffs(parts: &[(FrameRange, Option<PartCutoff>)]) -> Option<Cutoff> {
    let assessed = parts.iter().filter(|(_, part)| part.is_some()).count() as u32;
    let walls: Vec<(FrameRange, PartCutoff)> = parts
        .iter()
        .filter_map(|(range, part)| Some((*range, (*part)?)))
        .filter(|(_, wall)| wall.drop_db >= WALL_DROP_DB && wall.hz <= CUTOFF_MAX_HZ)
        .collect();
    let hz = median(&mut walls.iter().map(|(_, w)| w.hz).collect::<Vec<_>>());
    let steady: Vec<_> = walls
        .iter()
        .filter(|(_, w)| (w.hz - hz).abs() <= CUTOFF_SPREAD_HZ)
        .collect();
    let share = Share {
        parts: steady.len() as u32,
        of: assessed,
    };
    let enough =
        share.parts >= CUTOFF_MIN_PARTS && share.parts as f32 >= CUTOFF_MIN_SHARE * share.of as f32;
    enough.then(|| Cutoff {
        hz: hz as u32,
        drop_db: median(&mut steady.iter().map(|(_, w)| w.drop_db).collect::<Vec<_>>()),
        share,
        ranges: steady.iter().map(|(range, _)| *range).collect(),
    })
}

/// Looks for the wall of one lower rate along the track.
pub fn combine_walls(parts: &[(FrameRange, Option<PartWall>)]) -> Option<RateWall> {
    let of = parts.iter().filter(|(_, part)| part.is_some()).count() as u32;
    let at = |rate: u32| {
        parts.iter().filter_map(move |(range, part)| match part {
            Some(PartWall::At {
                source_rate,
                above_db,
            }) if *source_rate == rate => Some((*range, *above_db < EMPTY_MAX_DB)),
            _ => None,
        })
    };
    let source_rate = SOURCE_RATES.into_iter().max_by_key(|r| at(*r).count())?;
    let found = at(source_rate).count() as u32;
    let enough = found >= CUTOFF_MIN_PARTS && found as f32 >= CUTOFF_MIN_SHARE * of as f32;
    enough.then(|| RateWall {
        source_rate,
        empty_above: at(source_rate).all(|(_, empty)| empty),
        share: Share { parts: found, of },
        ranges: at(source_rate).map(|(range, _)| range).collect(),
    })
}
