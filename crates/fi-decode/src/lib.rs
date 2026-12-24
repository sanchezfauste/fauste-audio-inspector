//! Exact audio decoding for inspection (spec §3.2). Unlike a player, it
//! keeps every channel and every sample as stored, and hides nothing: what
//! could not be read becomes a fault with its position.

#![deny(clippy::indexing_slicing)]

use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::Path;

use fi_model::{Checksum, Codec, DecodeFault, FrameRange, SampleFormat, StreamInfo};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::well_known::{
    FORMAT_ID_FLAC, FORMAT_ID_MP1, FORMAT_ID_MP2, FORMAT_ID_MP3,
};
use symphonia::core::formats::{FormatId, FormatOptions, FormatReader, TrackType};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;

mod check;
mod faults;
mod samples;

use faults::FaultLog;

pub use check::{FileCheck, check_file};
pub use faults::MAX_FAULTS;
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// `Absent` unless the file was decoded to its end.
    pub checksum: Checksum,
    pub decoded_frames: u64,
    pub faults: Vec<DecodeFault>,
    /// Faults beyond the ones kept in `faults`.
    pub faults_omitted: u64,
}

type Reader = Box<dyn FormatReader>;

/// Decodes one file from start to end.
pub struct Decoder {
    format: Reader,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    info: StreamInfo,
    samples: Samples,
    /// Where the next block starts.
    position: u64,
    decoded_frames: u64,
    /// The stream was read to its end.
    ended: bool,
    /// Packet timestamps are exact sample counts. Only native FLAC
    /// guarantees it; other containers may round them.
    exact_timestamps: bool,
    faults: FaultLog,
    /// The first NaN or infinite sample, and how many there are.
    non_finite: Option<(u64, u64)>,
}

impl Decoder {
    /// Opens a file, for reading only.
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        // Some systems open a folder as if it were a file.
        if std::fs::metadata(path)?.is_dir() {
            return Err(OpenError::Io(ErrorKind::IsADirectory.into()));
        }
        let mut format = probe(File::open(path)?, path)?;
        if MPEG_AUDIO.contains(&format.format_info().format) {
            // Without a length in the file, symphonia estimates one from the
            // first frames of a stream it can seek in, and trims the audio
            // to it. This stream is only read forwards.
            format = probe(Forward(File::open(path)?), path)?;
        }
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
            exact_timestamps: format.format_info().format == FORMAT_ID_FLAC,
            faults: FaultLog::default(),
            non_finite: None,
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
                Err(error) => {
                    // A lossless file that ends early is a truncation, which
                    // `finish` works out from the declared length.
                    if !(ends_early(&error) && self.lossless_length().is_some()) {
                        self.corrupt_packet();
                    }
                    return None;
                }
            };
            if packet.track_id != self.track_id {
                continue;
            }
            if self.exact_timestamps {
                self.follow_timestamp(packet.pts.get());
            }
            let buf = match self.decoder.decode(&packet) {
                Ok(buf)
                    if buf.spec().channels().count() == usize::from(self.info.channels)
                        && !(self.exact_timestamps
                            && flac_frame_channels(&packet.data)
                                .is_some_and(|c| c != self.info.channels)) =>
                {
                    buf
                }
                _ => {
                    self.corrupt_packet();
                    self.position += packet.dur.get();
                    continue;
                }
            };
            let frames = buf.frames();
            if frames == 0 {
                continue;
            }
            self.samples.fill(&buf);
            let start = self.position;
            if let Samples::Float(channels) = &self.samples {
                note_non_finite(&mut self.non_finite, start, channels);
            }
            self.position += frames as u64;
            self.decoded_frames += frames as u64;
            return Some(Block {
                start,
                frames,
                samples: &self.samples,
            });
        }
    }

    /// symphonia drops a FLAC frame with a wrong checksum without saying so:
    /// the jump in the next frame's timestamp is the only sign of it.
    fn follow_timestamp(&mut self, timestamp: i64) {
        let Ok(timestamp) = u64::try_from(timestamp) else {
            return;
        };
        if timestamp > self.position {
            self.faults.push(DecodeFault::Gap(FrameRange {
                start: self.position,
                end: timestamp,
            }));
            self.position = timestamp;
        } else if timestamp < self.position {
            // Audio that repeats an earlier position does not belong here.
            self.corrupt_packet();
        }
    }

    fn corrupt_packet(&mut self) {
        self.faults
            .push(DecodeFault::CorruptPacket { at: self.position });
    }

    /// The declared length, where it is an exact promise.
    fn lossless_length(&self) -> Option<u64> {
        self.info
            .declared_frames
            .filter(|_| self.info.codec.is_lossless() == Some(true))
    }

    pub fn finish(mut self) -> Outcome {
        let length = self.lossless_length();
        // A checksum covers the whole stream: a part of it proves nothing.
        // Bytes after the last frame, such as an old tag, do not count.
        let whole = self.ended || length == Some(self.decoded_frames);
        let verified = whole.then(|| self.decoder.finalize().verify_ok).flatten();
        if let Some((first_at, count)) = self.non_finite {
            self.faults.push(DecodeFault::NonFinite { first_at, count });
        }
        if let Some(expected) = length
            && self.position < expected
        {
            self.faults.push(DecodeFault::Truncated {
                expected,
                decoded: self.position,
            });
        }
        let (faults, faults_omitted) = self.faults.into_parts();
        Outcome {
            checksum: match verified {
                Some(true) => Checksum::Match,
                Some(false) => Checksum::Mismatch,
                None => Checksum::Absent,
            },
            decoded_frames: self.decoded_frames,
            faults,
            faults_omitted,
        }
    }
}

fn ends_early(error: &Error) -> bool {
    matches!(error, Error::IoError(e) if e.kind() == ErrorKind::UnexpectedEof)
}

/// How many channels a FLAC frame holds, from its header (RFC 9639, 9.1.3).
/// The decoder does not notice a frame with fewer than the stream.
fn flac_frame_channels(frame: &[u8]) -> Option<u16> {
    match frame.get(3)? >> 4 {
        independent @ 0..=7 => Some(u16::from(independent) + 1),
        // Left/side, side/right and mid/side.
        8..=10 => Some(2),
        _ => None,
    }
}

fn note_non_finite(seen: &mut Option<(u64, u64)>, start: u64, channels: &[Vec<f32>]) {
    let invalid = |v: &f32| !v.is_finite();
    let first = channels
        .iter()
        .filter_map(|c| c.iter().position(invalid))
        .min();
    if let Some(first) = first {
        let count: usize = channels
            .iter()
            .map(|c| c.iter().filter(|v| invalid(v)).count())
            .sum();
        let (_, total) = seen.get_or_insert((start + first as u64, 0));
        *total += count as u64;
    }
}

const MPEG_AUDIO: [FormatId; 3] = [FORMAT_ID_MP1, FORMAT_ID_MP2, FORMAT_ID_MP3];

/// A file that does not offer to seek.
struct Forward(File);

impl Read for Forward {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl Seek for Forward {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(to)
    }
}

impl MediaSource for Forward {
    fn is_seekable(&self) -> bool {
        false
    }

    fn byte_len(&self) -> Option<u64> {
        None
    }
}

/// Recognises the format of a file. Its content decides; the extension is a
/// hint.
fn probe(source: impl MediaSource + 'static, path: &Path) -> Result<Reader, OpenError> {
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(extension);
    }
    let stream = MediaSourceStream::new(Box::new(source), Default::default());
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
    let bits = match codec {
        Codec::Alac => params.extra_data.as_deref().and_then(alac_bits),
        _ => params.bits_per_sample,
    };
    let format = match bits {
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

/// The bit depth in an ALAC decoder configuration, which symphonia does not
/// pass on.
fn alac_bits(config: &[u8]) -> Option<u32> {
    let bits = u32::from(*config.get(5)?);
    [16, 20, 24, 32].contains(&bits).then_some(bits)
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
