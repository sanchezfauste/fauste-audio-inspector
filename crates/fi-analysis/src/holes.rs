//! D3: high bands that switch off and on.
//!
//! An encoder short of bits drops a whole band for a block and brings it
//! back later. In a recording the same band dies away; it does not vanish
//! from one block to the next while the band below goes on.

use fi_dsp::PowerSpectrum;
use fi_model::{BandHoles, FrameRange, Share};

use crate::Part;
use crate::part::median;
use crate::thresholds::{
    HOLE_MIN_HZ, HOLE_MIN_PARTS, HOLE_MIN_RATE, HOLE_MIN_SHARE, HOLE_OFF_DB, HOLE_ON_DB,
    HOLE_STEADY_DB, ROUNDING_NOISE,
};

const LEN: usize = 1024;
const HOP: usize = LEN / 2;
/// The hops from one window to the next that shares nothing with it.
const APART: usize = LEN / HOP;
const BAND_HZ: f32 = 1_000.0;
const MAX_RATE: u32 = 48_000;

pub struct HoleDetector {
    rate: u32,
    spectrum: PowerSpectrum,
}

/// How often a band switches off in one part.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PartHoles {
    /// The lowest band that does.
    pub from_hz: f32,
    /// Per second.
    pub rate: f32,
}

impl HoleDetector {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            spectrum: PowerSpectrum::new(LEN),
        }
    }

    /// `None` when no high band has enough sound.
    pub fn part(&mut self, part: &Part) -> Option<PartHoles> {
        if self.rate > MAX_RATE {
            return None;
        }
        let bands = ((self.rate as f32 / 2.0 - HOLE_MIN_HZ) / BAND_HZ) as usize;
        let mut result: Option<PartHoles> = None;
        for channel in &part.channels {
            let levels = self.levels(channel, bands);
            let blocks = levels.len();
            let seconds = (blocks * HOP) as f32 / self.rate as f32;
            for band in 1..=bands {
                let at = |block: usize, band: usize| {
                    let level = levels.get(block).and_then(|l| l.get(band));
                    level.copied().unwrap_or(0.0)
                };
                let on = |block, band| at(block, band) >= HOLE_ON_DB;
                if !(0..blocks).any(|b| on(b, band) && on(b, band - 1)) {
                    continue;
                }
                // From on to off between two windows that touch, while a band
                // below keeps its level: in a sound that dies away all fall.
                // The hole may begin inside the band just below, so the next
                // one down will do too.
                let steady = |b: usize, below: usize| {
                    let least = HOLE_ON_DB.max(at(b - APART, below) - HOLE_STEADY_DB);
                    (b - APART..=b).all(|now| at(now, below) >= least)
                };
                let falls = (APART..blocks)
                    .filter(|b| on(b - APART, band) && at(*b, band) <= HOLE_OFF_DB)
                    .filter(|b| (band.saturating_sub(2)..band).any(|below| steady(*b, below)))
                    .filter(|b| at(b - 1, band) > HOLE_OFF_DB)
                    .count();
                let rate = falls as f32 / seconds;
                let from_hz = HOLE_MIN_HZ + (band - 1) as f32 * BAND_HZ;
                if result.is_none_or(|r| rate > r.rate) {
                    result = Some(PartHoles { from_hz, rate });
                }
            }
        }
        result
    }

    /// The level of each band in each block, in dB over the noise of
    /// rounding to 16 bits. Band 0 lies just below the first one watched.
    fn levels(&mut self, channel: &[f32], bands: usize) -> Vec<Vec<f32>> {
        let floor = 6.0 * ROUNDING_NOISE * ROUNDING_NOISE / LEN as f32;
        let width = BAND_HZ / (self.rate as f32 / LEN as f32);
        let first = HOLE_MIN_HZ / BAND_HZ - 1.0;
        let mut power = vec![0.0f32; self.spectrum.bins()];
        channel
            .windows(LEN)
            .step_by(HOP)
            .map(|frame| {
                power.fill(0.0);
                self.spectrum.add(frame, &mut power);
                (0..=bands)
                    .map(|band| {
                        // One bin less at each end: the window leaks.
                        let from = ((first + band as f32) * width) as usize + 2;
                        let to = ((first + band as f32 + 1.0) * width) as usize - 1;
                        let bins = power.get(from..to).unwrap_or_default();
                        let mean = bins.iter().sum::<f32>() / bins.len().max(1) as f32;
                        10.0 * (mean / floor + 1e-3).log10()
                    })
                    .collect()
            })
            .collect()
    }
}

/// Counts the parts where a band switches off again and again.
pub fn combine_holes(parts: &[(FrameRange, Option<PartHoles>)]) -> Option<BandHoles> {
    let of = parts.iter().filter(|(_, part)| part.is_some()).count() as u32;
    let found: Vec<(FrameRange, PartHoles)> = parts
        .iter()
        .filter_map(|(range, part)| Some((*range, (*part)?)))
        .filter(|(_, holes)| holes.rate >= HOLE_MIN_RATE)
        .collect();
    let share = Share {
        parts: found.len() as u32,
        of,
    };
    let enough = share.parts >= HOLE_MIN_PARTS && share.parts as f32 >= HOLE_MIN_SHARE * of as f32;
    enough.then(|| BandHoles {
        from_hz: median(&mut found.iter().map(|(_, h)| h.from_hz).collect::<Vec<_>>()) as u32,
        share,
        ranges: found.iter().map(|(range, _)| *range).collect(),
    })
}
