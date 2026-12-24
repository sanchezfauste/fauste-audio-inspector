//! The detectors of spec §5: what the signal of a file shows about where it
//! comes from. They measure; `fi-model` decides what it means.

#![deny(clippy::indexing_slicing)]

mod framing;
mod part;
mod thresholds;

pub use framing::{FramingDetector, PartFraming, combine_framing};
pub use part::Part;
pub use thresholds::THRESHOLDS_VERSION;
