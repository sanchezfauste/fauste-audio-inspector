//! Two passages that differ only in their sound, a blind test to know whether
//! a person hears the difference, and the device to hear them.
//!
//! It knows nothing of the window nor of any language.

#![deny(clippy::indexing_slicing)]

mod mix;
mod output;
mod pair;
mod passage;
mod prepare;
mod simulate;
mod trial;

pub use mix::{Control, Mix};
pub use output::{Device, Playing, Sink};
pub use pair::Pair;
pub use passage::Passage;
pub use prepare::{Plan, Ready, SECONDS, With, prepare};
pub use simulate::{BITRATES, can_simulate, simulate};
pub use trial::{ROUNDS, Score, Side, Trial};

/// Why two sounds cannot be compared.
#[derive(Debug, thiserror::Error)]
pub enum ListenError {
    #[error(transparent)]
    Open(#[from] fi_decode::OpenError),
    #[error("more than two channels")]
    Channels,
    #[error("shorter than a second")]
    Short,
    #[error("silence")]
    Silence,
    #[error("a rate that an MP3 does not hold")]
    Rate,
    #[error("a rate or a level that no sound has")]
    Strange,
    #[error("not the same recording")]
    Different,
    #[error("the encoder failed: {0}")]
    Encoder(String),
    #[error("no device to play on")]
    NoDevice,
    #[error("the device failed: {0}")]
    Device(String),
}
