//! Exact audio decoding for inspection (spec §3.2). Unlike a player, it
//! keeps every channel and every sample as stored, and hides nothing: what
//! could not be read becomes a fault with its position.

#![deny(clippy::indexing_slicing)]

use std::io::ErrorKind;
use std::path::Path;

use fi_model::{Checksum, DecodeFault, StreamInfo};
use symphonia::core::errors::Error;

mod ape;
mod check;
mod dsd;
mod faults;
mod files;
mod opus;
mod parts;
mod samples;
mod source;
mod symph;
mod wavpack;

use parts::PartsDecoder;
use symph::SymphoniaDecoder;

pub use check::{FileCheck, check_file};
pub use faults::MAX_FAULTS;
pub use files::{EXTENSIONS, Found, by_name, find_audio, is_audio};
pub use samples::Samples;

/// Why a file could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("the file could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("the format is not supported")]
    Unsupported,
    #[error("stereo FLAC of 32 bits is not supported yet")]
    StereoFlac32,
    #[error("this variant of the format is not supported: {0:?}")]
    Variant(Variant),
    #[error("the file has no audio")]
    NoAudio,
    #[error("the file is malformed: {0}")]
    Malformed(String),
}

/// What a known format can hold and cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    /// WavPack with loss, or that needs its correction file.
    HybridWavPack,
    MultichannelWavPack,
    /// DSD inside WavPack.
    DsdWavPack,
    /// DSDIFF compressed with DST.
    CompressedDsd,
    MultichannelOpus,
    /// No file was found to check the conversion of its samples with.
    FloatMonkeysAudio,
}

impl From<Error> for OpenError {
    fn from(error: Error) -> Self {
        match error {
            // The file ends inside its own headers.
            Error::IoError(e) if e.kind() == ErrorKind::UnexpectedEof => {
                Self::Malformed("it ends too early".to_owned())
            }
            Error::IoError(e) => Self::Io(e),
            Error::Unsupported(_) => Self::Unsupported,
            other => Self::Malformed(other.to_string()),
        }
    }
}

/// A run of decoded audio.
#[derive(Debug)]
pub struct Block<'a> {
    /// The position of the first frame in the stream.
    pub start: u64,
    pub frames: usize,
    pub samples: &'a Samples,
}

/// What decoding a file showed.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Outcome {
    /// `Absent` unless the file was decoded to its end.
    pub checksum: Checksum,
    pub decoded_frames: u64,
    pub faults: Vec<DecodeFault>,
    /// Faults beyond the ones kept in `faults`.
    pub faults_omitted: u64,
}

/// Decodes one file from start to end.
pub struct Decoder(Inner);

enum Inner {
    Symphonia(Box<SymphoniaDecoder>),
    Parts(PartsDecoder),
}

impl Decoder {
    /// Opens a file, for reading only. Its first bytes say what it is.
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        // Some systems open a folder as if it were a file.
        let kind = std::fs::metadata(path)?;
        if kind.is_dir() {
            return Err(OpenError::Io(ErrorKind::IsADirectory.into()));
        }
        // A pipe would keep us waiting for someone to write into it.
        if !kind.is_file() {
            return Err(OpenError::Unsupported);
        }
        Ok(Self(match parts::open(path)? {
            Some(decoder) => Inner::Parts(decoder),
            None => Inner::Symphonia(Box::new(SymphoniaDecoder::open(path)?)),
        }))
    }

    pub fn info(&self) -> &StreamInfo {
        match &self.0 {
            Inner::Symphonia(decoder) => decoder.info(),
            Inner::Parts(decoder) => decoder.info(),
        }
    }

    /// The next run of audio, `None` at the end. What goes wrong on the way
    /// is a fault in the outcome, not an error here.
    pub fn next_block(&mut self) -> Option<Block<'_>> {
        match &mut self.0 {
            Inner::Symphonia(decoder) => decoder.next_block(),
            Inner::Parts(decoder) => decoder.next_block(),
        }
    }

    pub fn finish(self) -> Outcome {
        match self.0 {
            Inner::Symphonia(decoder) => decoder.finish(),
            Inner::Parts(decoder) => decoder.finish(),
        }
    }
}
