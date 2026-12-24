//! Pure signal processing for the detectors: windows, power spectra, and the
//! transforms of lossy codecs, which can be applied at any alignment.

#![deny(clippy::indexing_slicing)]

mod mdct;
mod mp3;
mod spectrum;
mod window;

pub use mdct::Mdct;
pub use mp3::{MP3_LINES, Mp3Filterbank};
pub use spectrum::PowerSpectrum;
pub use window::{hann, kbd, sine, vorbis};
