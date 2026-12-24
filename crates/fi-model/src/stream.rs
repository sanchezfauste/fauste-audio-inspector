//! What a file says about its audio.

/// How the audio is encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Codec {
    Flac,
    Alac,
    /// Uncompressed samples (WAV, AIFF, CAF).
    Pcm,
    Mp3,
    Aac,
    Vorbis,
    /// Anything else the decoder reads, by its short name.
    Other(String),
}

impl Codec {
    /// `None` when the application does not know the codec.
    pub fn is_lossless(&self) -> Option<bool> {
        match self {
            Self::Flac | Self::Alac | Self::Pcm => Some(true),
            Self::Mp3 | Self::Aac | Self::Vorbis => Some(false),
            Self::Other(_) => None,
        }
    }
}

/// How each sample is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    Int { bits: u8 },
    Float,
}

/// A stretch of audio, in frames; `end` is exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRange {
    pub start: u64,
    pub end: u64,
}

impl FrameRange {
    /// Start and end in seconds; `None` when the rate is 0.
    pub fn seconds(&self, sample_rate: u32) -> Option<(f64, f64)> {
        (sample_rate > 0).then(|| {
            let rate = f64::from(sample_rate);
            (self.start as f64 / rate, self.end as f64 / rate)
        })
    }
}

/// The audio stream of a file, as its headers describe it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamInfo {
    pub codec: Codec,
    pub sample_rate: u32,
    pub channels: u16,
    /// `None` for lossy codecs, whose output has no original sample format.
    pub format: Option<SampleFormat>,
    /// The length, only when the file stores it (never an estimate).
    pub declared_frames: Option<u64>,
}
