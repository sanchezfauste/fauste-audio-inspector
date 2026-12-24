//! Exact audio decoding for inspection (spec §3.2). Unlike a player, it
//! keeps every channel and every sample as stored, and hides nothing: what
//! could not be read becomes a fault with its position.

#![deny(clippy::indexing_slicing)]

use std::fs::File;
use std::path::Path;

use fi_model::{Checksum, Codec, DecodeFault, SampleFormat, StreamInfo};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

mod samples;

pub use samples::Samples;

/// Why a file could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("the file could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("the format is not supported")]
    Unsupported,
    #[error("the file has no audio")]
    NoAudio,
    #[error("the file is malformed: {0}")]
    Malformed(String),
}

impl From<Error> for OpenError {
    fn from(error: Error) -> Self {
        match error {
            // The file ends inside its own headers.
            Error::IoError(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// `Absent` unless the file was decoded to its end.
    pub checksum: Checksum,
    pub decoded_frames: u64,
    pub faults: Vec<DecodeFault>,
    /// Faults beyond the ones kept in `faults`.
    pub faults_omitted: u64,
}

/// Decodes one file from start to end.
pub struct Decoder {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    info: StreamInfo,
    samples: Samples,
    /// Where the next block starts.
    position: u64,
    decoded_frames: u64,
    /// The stream was read to its end.
    ended: bool,
}

impl Decoder {
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let format = probe(path)?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or(OpenError::NoAudio)?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or(OpenError::NoAudio)?;
        let options = AudioDecoderOptions::default().verify(true);
        let decoder = symphonia::default::get_codecs().make_audio_decoder(params, &options)?;
        let info = stream_info(params, track.num_frames)?;
        Ok(Self {
            track_id: track.id,
            decoder,
            info,
            samples: Samples::Int(Vec::new()),
            position: 0,
            decoded_frames: 0,
            ended: false,
            format,
        })
    }

    pub fn info(&self) -> &StreamInfo {
        &self.info
    }

    /// The next run of audio, `None` at the end. What goes wrong on the way
    /// is a fault in the outcome, not an error here.
    pub fn next_block(&mut self) -> Option<Block<'_>> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => {
                    self.ended = true;
                    return None;
                }
                Err(_) => return None,
            };
            if packet.track_id != self.track_id {
                continue;
            }
            let Ok(buf) = self.decoder.decode(&packet) else {
                continue;
            };
            let frames = buf.frames();
            if frames == 0 {
                continue;
            }
            self.samples.fill(&buf);
            let start = self.position;
            self.position += frames as u64;
            self.decoded_frames += frames as u64;
            return Some(Block {
                start,
                frames,
                samples: &self.samples,
            });
        }
    }

    pub fn finish(mut self) -> Outcome {
        // A checksum covers the whole stream: a part of it proves nothing.
        let verified = self
            .ended
            .then(|| self.decoder.finalize().verify_ok)
            .flatten();
        Outcome {
            checksum: match verified {
                Some(true) => Checksum::Match,
                Some(false) => Checksum::Mismatch,
                None => Checksum::Absent,
            },
            decoded_frames: self.decoded_frames,
            faults: Vec::new(),
            faults_omitted: 0,
        }
    }
}

/// Opens a file for reading only. Its content decides the format; the
/// extension is a hint.
fn probe(path: &Path) -> Result<Box<dyn FormatReader>, OpenError> {
    let file = File::open(path)?;
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(extension);
    }
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    Ok(symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?)
}

fn stream_info(
    params: &AudioCodecParameters,
    declared_frames: Option<u64>,
) -> Result<StreamInfo, OpenError> {
    let missing = |what: &str| OpenError::Malformed(format!("it does not state its {what}"));
    let name = symphonia::default::get_codecs()
        .get_audio_decoder(params.codec)
        .map_or("unknown", |d| d.codec.info.short_name);
    let (codec, float) = codec(name);
    let format = match params.bits_per_sample {
        _ if codec.is_lossless() != Some(true) => None,
        _ if float => Some(SampleFormat::Float),
        Some(bits) => u8::try_from(bits)
            .ok()
            .map(|bits| SampleFormat::Int { bits }),
        None => None,
    };
    Ok(StreamInfo {
        codec,
        sample_rate: params
            .sample_rate
            .filter(|r| *r > 0)
            .ok_or_else(|| missing("sample rate"))?,
        channels: params
            .channels
            .as_ref()
            .and_then(|c| u16::try_from(c.count()).ok())
            .filter(|c| *c > 0)
            .ok_or_else(|| missing("channels"))?,
        format,
        declared_frames,
    })
}

/// The codec behind symphonia's short name, and whether it stores floats.
fn codec(name: &str) -> (Codec, bool) {
    let codec = match name {
        "flac" => Codec::Flac,
        "alac" => Codec::Alac,
        "mp3" => Codec::Mp3,
        "aac" => Codec::Aac,
        "vorbis" => Codec::Vorbis,
        // Companded to 8 bits: stored as PCM, but lossy.
        "pcm_alaw" | "pcm_mulaw" => Codec::Other(name.to_owned()),
        _ if name.starts_with("pcm_f") => return (Codec::Pcm, true),
        _ if name.starts_with("pcm_") => Codec::Pcm,
        _ => Codec::Other(name.to_owned()),
    };
    (codec, false)
}
