//! How a track was mastered: what was measured, and the rules that say what
//! is worth telling (phase 3 design). None of it is better or worse, and none
//! changes the result of a track.

use crate::Marks;

/// The highest value of something, and the frame where it is.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Peak {
    pub value: f32,
    pub at: u64,
}

/// ITU-R BS.1770 and EBU R 128.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Loudness {
    /// Of the whole track, in LUFS.
    pub integrated: f32,
    /// Loudness range, in LU. Not known below 3 seconds.
    pub range: Option<f32>,
    /// The loudest 3 seconds, in LUFS, and where they start.
    pub loudest: Option<Peak>,
}

/// A third of an octave of the average spectrum.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Band {
    pub hz: f32,
    /// Its power, where a full-scale sine is 0 dB.
    pub db: f32,
}

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Mastering {
    /// `None` in silence.
    pub loudness: Option<Loudness>,
    /// Between the samples, in dBTP.
    pub true_peak: Option<Peak>,
    /// Of the samples, in dBFS.
    pub sample_peak_db: Option<f32>,
    /// Before it is rounded. `None` below 3 seconds, and where there is too
    /// little sound for it to mean something.
    pub dynamic_range: Option<f32>,
    /// Places where the wave is flat at its highest or lowest level.
    pub clipping: Marks,
    /// The longest of them, in samples.
    pub clipped_longest: u32,
    /// Of left and right, from -1 to 1.
    pub correlation: Option<f32>,
    /// How much louder the left channel is than the right one, in dB.
    pub balance_db: Option<f32>,
    /// Left and right are the same.
    pub identical: bool,
    /// For each channel, whether it is silent all along.
    pub silent: Vec<bool>,
    /// For each channel, the mean of its samples, with full scale at 1.
    pub offset: Vec<f32>,
    /// The quietest 0.4 seconds that are not complete silence, in dBFS.
    pub quietest_db: Option<f32>,
    pub spectrum: Vec<Band>,
    /// The loudness of the 3 seconds that end at each second, in LUFS, for
    /// the first hundred hours.
    pub curve: Vec<Option<f32>>,
}

/// How much louder the loud moments are than the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dynamics {
    /// Narrow, and loud as well.
    Pushed,
    Narrow,
    Moderate,
    Wide,
}

/// Something to tell about how a track was mastered: rules M1 to M8.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Remark {
    /// M8: nothing was measured.
    Silent,
    /// M8: too short, or with too little sound, for its dynamic range.
    TooShort,
    /// M3.
    Dynamics(Dynamics),
    /// M1.
    Clipped,
    /// M2: the peak between the samples.
    OverLimit(Peak),
    /// M2: the same peak, when the samples themselves go over.
    SamplesOverLimit(Peak),
    /// M4.
    Mono,
    /// M5.
    SilentChannel(usize),
    QuieterChannel {
        channel: usize,
        db: f32,
    },
    /// M6.
    Opposite,
    /// M7: with full scale at 1.
    Offset(f32),
}

impl Mastering {
    const CLIPPED_PLACES: u32 = 10;
    const CLIPPED_SAMPLES: u32 = 10;
    /// The error that the standard allows is of some tenths.
    const OVER_LIMIT_DB: f32 = 0.3;
    /// As loud as streaming services play it, or more, in LUFS.
    const LOUD: f32 = -14.0;
    const QUIETER_DB: f32 = 6.0;
    const OPPOSITE: f32 = -0.5;
    const OFFSET: f32 = 0.005;

    /// The dynamic range as it is always given: a whole number.
    pub fn dr(&self) -> Option<i32> {
        self.dynamic_range.map(|range| range.round() as i32)
    }

    /// What is worth telling, the most general first.
    pub fn remarks(&self) -> Vec<Remark> {
        if self.silent.iter().all(|silent| *silent) {
            return vec![Remark::Silent];
        }
        let is_loud = self.loudness.is_some_and(|l| l.integrated >= Self::LOUD);
        let mut out = vec![match self.dr() {
            None => Remark::TooShort,
            Some(..=7) if is_loud => Remark::Dynamics(Dynamics::Pushed),
            Some(..=7) => Remark::Dynamics(Dynamics::Narrow),
            Some(8..=13) => Remark::Dynamics(Dynamics::Moderate),
            Some(14..) => Remark::Dynamics(Dynamics::Wide),
        }];
        if self.clipping.total >= Self::CLIPPED_PLACES
            || self.clipped_longest >= Self::CLIPPED_SAMPLES
        {
            out.push(Remark::Clipped);
        }
        let over = self
            .true_peak
            .filter(|peak| peak.value > Self::OVER_LIMIT_DB);
        let of_samples = self.sample_peak_db.is_some_and(|peak| peak > 0.0);
        out.extend(over.map(if of_samples {
            Remark::SamplesOverLimit
        } else {
            Remark::OverLimit
        }));
        if self.identical {
            out.push(Remark::Mono);
        }
        let silent = self
            .silent
            .iter()
            .enumerate()
            .filter(|(_, silent)| **silent);
        // With more channels, an empty one is usual.
        if self.silent.len() == 2 {
            out.extend(silent.map(|(channel, _)| Remark::SilentChannel(channel)));
        }
        if let Some(db) = self.balance_db.filter(|db| db.abs() >= Self::QUIETER_DB) {
            out.push(Remark::QuieterChannel {
                channel: usize::from(db > 0.0),
                db: db.abs(),
            });
        }
        if self.correlation.is_some_and(|value| value < Self::OPPOSITE) {
            out.push(Remark::Opposite);
        }
        let offset = self.offset.iter().fold(0.0f32, |max, v| max.max(v.abs()));
        if offset > Self::OFFSET {
            out.push(Remark::Offset(offset));
        }
        out
    }
}
