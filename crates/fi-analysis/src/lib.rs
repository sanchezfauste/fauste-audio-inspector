//! The detectors of spec §5: what the signal of a file shows about where it
//! comes from. They measure; `fi-model` decides what it means.

#![deny(clippy::indexing_slicing)]

mod analyze;
mod bits;
mod damage;
mod framing;
mod holes;
mod mastering;
mod part;
mod pool;
mod spectrogram;
mod spectrum;
mod thresholds;

pub use analyze::{Coverage, Limit, PartFindings, Report, analyze};
pub use bits::BitCounter;
pub use damage::DamageDetector;
pub use framing::{FramingDetector, PartFraming, combine_framing};
pub use holes::{HoleDetector, PartHoles, combine_holes};
pub use mastering::MasteringMeter;
pub use part::Part;
pub use pool::{Job, JobResult, Pool};
pub use spectrogram::{Spectrogram, spectrogram};
pub use spectrum::{
    PartCutoff, PartSpectrum, PartWall, SpectrumDetector, combine_cutoffs, combine_walls,
};
pub use thresholds::{REPORT_VERSION, THRESHOLDS_VERSION};
