//! Exact audio decoding for inspection (spec §3.2). Unlike a player, it
//! keeps every channel and every sample as stored, and hides nothing: what
//! could not be read becomes a fault with its position.

#![deny(clippy::indexing_slicing)]

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use fi_model::{Checksum, Codec, DecodeFault, FrameRange, SampleFormat, StreamInfo};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::well_known::{
    FORMAT_ID_ADTS, FORMAT_ID_CAF, FORMAT_ID_FLAC, FORMAT_ID_OGG,
};
use symphonia::core::formats::{Track, TrackType};

mod check;
mod faults;
mod files;
mod samples;
mod source;

use faults::FaultLog;
use source::Reader;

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

/// Decodes one file from start to end.
pub struct Decoder {
    path: PathBuf,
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
    /// The timestamp of the first frame, once it is known. A FLAC cut from a
    /// longer stream does not start at zero.
    origin: Option<u64>,
    /// The file is read forwards because its structure is broken, so
    /// something is missing even if nothing else shows it.
    broken: bool,
    /// The file holds several streams one after another.
    chained: bool,
    /// How far the declared length may be from the decoded one.
    length_tolerance: u64,
    /// Audio decoded, in the time units of the packets.
    covered: u64,
    /// The timestamps of an Ogg stream: where it starts, and how far it
    /// goes. symphonia gives no length when a page is damaged.
    span: Option<(i64, u64)>,
    faults: FaultLog,
    /// The first NaN or infinite sample, and how many there are.
    non_finite: Option<(u64, u64)>,
}

impl Decoder {
    /// Opens a file, for reading only.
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
        let (format, broken) = source::open(path)?;
        let container = format.format_info().format;
        let (track, params) = audio_track(&format).ok_or(OpenError::NoAudio)?;
        let options = AudioDecoderOptions::default().verify(true);
        let decoder = symphonia::default::get_codecs().make_audio_decoder(params, &options)?;
        // The length of an ADTS stream is an estimate.
        let declared = track.num_frames.filter(|_| container != FORMAT_ID_ADTS);
        let info = stream_info(params, declared)?;
        let deep = info.format == Some(SampleFormat::Int { bits: 32 });
        if info.codec == Codec::Flac && info.channels == 2 && deep {
            return Err(OpenError::StereoFlac32);
        }
        let length_tolerance = match info.codec.is_lossless() {
            // The declared length may include the padding of the last packet.
            Some(true) if container == FORMAT_ID_CAF && info.codec != Codec::Pcm => ALAC_FRAMES,
            Some(true) => 0,
            _ => LOSSY_TOLERANCE,
        };
        let numbered_from_zero = declared.is_some() || params.verification_check.is_some();
        Ok(Self {
            track_id: track.id,
            decoder,
            info,
            samples: Samples::Int(Vec::new()),
            position: 0,
            decoded_frames: 0,
            ended: false,
            exact_timestamps: container == FORMAT_ID_FLAC,
            origin: numbered_from_zero.then_some(0),
            broken,
            chained: false,
            length_tolerance,
            covered: 0,
            span: (container == FORMAT_ID_OGG).then_some((i64::MAX, 0)),
            path: path.to_owned(),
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
                Err(Error::ResetRequired) if self.next_stream() => continue,
                Err(error) => {
                    if self.decoded_frames == 0 && !self.broken && self.read_forwards() {
                        continue;
                    }
                    self.stopped_by(&error);
                    return None;
                }
            };
            if packet.track_id != self.track_id {
                continue;
            }
            if self.exact_timestamps {
                self.follow_timestamp(packet.pts.get());
            }
            if let Some((first, length)) = &mut self.span {
                let start = packet.pts.get();
                *first = start.min(*first);
                *length = start.abs_diff(*first).saturating_add(packet.dur.get());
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
            self.covered += packet.dur.get();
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
        let timestamp = timestamp.saturating_sub(*self.origin.get_or_insert(timestamp));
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

    /// Goes on with the next of several streams in one file.
    fn next_stream(&mut self) -> bool {
        let Some((track, params)) = audio_track(&self.format) else {
            return false;
        };
        let same = params.sample_rate == Some(self.info.sample_rate);
        let options = AudioDecoderOptions::default();
        match symphonia::default::get_codecs().make_audio_decoder(params, &options) {
            Ok(decoder) if same => {
                self.track_id = track.id;
                self.decoder = decoder;
                self.chained = true;
                true
            }
            _ => false,
        }
    }

    /// Starts again without seeking. A cut MP4 whose index comes first can
    /// still be read up to the cut.
    fn read_forwards(&mut self) -> bool {
        let Ok(format) = source::open_forward(&self.path) else {
            return false;
        };
        self.format = format;
        self.broken = true;
        self.decoder.reset();
        true
    }

    fn stopped_by(&mut self, error: &Error) {
        if !matches!(error, Error::IoError(e) if e.kind() == ErrorKind::UnexpectedEof) {
            self.corrupt_packet();
        } else if self.info.declared_frames.is_none() {
            if self.info.codec == Codec::Pcm {
                // Written to a pipe, the header could not state the length.
                self.ended = true;
            } else {
                self.corrupt_packet();
            }
        }
        // Otherwise `finish` works out what is missing.
    }

    /// Compares what was decoded with what the file declares.
    fn missing_audio(&self) -> Option<DecodeFault> {
        if self.chained {
            return None;
        }
        let spanned = self.span.map(|(_, length)| length);
        let expected = self.info.declared_frames.or(spanned)?;
        let exact = self.info.codec.is_lossless() == Some(true);
        // symphonia ignores the AAC extension that doubles the rate, so the
        // frames of such a file are half of what it declares.
        let decoded = match self.info.codec {
            Codec::Aac => self.covered,
            _ => self.position,
        };
        if decoded.saturating_add(self.length_tolerance) >= expected {
            None
        } else if exact {
            Some(DecodeFault::Truncated { expected, decoded })
        } else {
            Some(DecodeFault::Incomplete { expected, decoded })
        }
    }

    pub fn finish(mut self) -> Outcome {
        // A checksum covers one whole stream: a part of it proves nothing.
        let verified = (self.ended && !self.chained)
            .then(|| self.decoder.finalize().verify_ok)
            .flatten();
        if let Some((first_at, count)) = self.non_finite {
            self.faults
                .push_always(DecodeFault::NonFinite { first_at, count });
        }
        if let Some(missing) = self.missing_audio() {
            self.faults.push_always(missing);
        } else if self.broken && self.faults.is_empty() {
            self.corrupt_packet();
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

/// The frames in a packet of ALAC.
const ALAC_FRAMES: u64 = 4096;

/// Four MP3 frames, 0.1 s at 44.1 kHz. Lossy formats state their length less
/// strictly: encoders count their delay and padding in different ways.
const LOSSY_TOLERANCE: u64 = 4 * 1152;

fn audio_track(format: &Reader) -> Option<(&Track, &AudioCodecParameters)> {
    let track = format.default_track(TrackType::Audio)?;
    Some((track, track.codec_params.as_ref()?.audio()?))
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
fn alac_bits(mut config: &[u8]) -> Option<u32> {
    // CAF files may keep the two QuickTime atoms around it.
    for atom in [b"frma", b"alac"] {
        if config.get(4..8) == Some(atom.as_slice()) {
            config = config.get(12..)?;
        }
    }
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
