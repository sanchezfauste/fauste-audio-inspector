//! Calibration of the detectors (spec §6). A developer tool: it analyses
//! recordings of proven origin and lossy versions of them, and counts how
//! often each result appears.
//!
//! Its results never name a track: albums and tracks are numbers.

mod damage;
mod manifest;
mod run;
mod summary;
mod variant;

pub use damage::damage;
pub use manifest::{Class, ManifestError, Set, Track, manifest};
pub use run::{Measured, measure, run};
pub use summary::{interval, summary};
pub use variant::Variant;
