//! The formats read here, part by part: WavPack, Monkey's Audio and DSD.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use fi_model::{Checksum, DecodeFault, FrameRange, StreamInfo};

use crate::faults::FaultLog;
use crate::samples::note_non_finite;
use crate::{Block, OpenError, Outcome, Samples, ape, dsd, wavpack};

/// What comes next in a file.
pub(crate) enum Part {
    /// Audio, in the samples given.
    Audio { frames: usize },
    /// Audio that is in the file and cannot be decoded.
    Lost { frames: u64 },
    /// Something that does not belong where it is.
    Stray,
    /// Nothing more. The length declared says whether something is missing.
    End,
}

/// A file read part by part.
pub(crate) trait Parts {
    fn next(&mut self, samples: &mut Samples) -> Part;

    /// Every part carries a sum of its audio, checked as it is decoded.
    fn is_summed(&self) -> bool;
}

/// What a file says about its audio, and what reads it.
pub(crate) type Opened = Result<(StreamInfo, Box<dyn Parts>), OpenError>;

/// Parts without audio in a row after which a file is given up.
const MAX_WITHOUT_AUDIO: usize = 10_000;

/// Counts the audio of the parts, and notes what is missing between them.
pub(crate) struct PartsDecoder {
    info: StreamInfo,
    parts: Box<dyn Parts>,
    samples: Samples,
    position: u64,
    decoded_frames: u64,
    ended: bool,
    faults: FaultLog,
    non_finite: Option<(u64, u64)>,
}

/// Opens a file of one of these formats, `None` if it is of another.
pub(crate) fn open(path: &Path) -> Result<Option<PartsDecoder>, OpenError> {
    let mut file = File::open(path)?;
    let start = after_tag(&mut file)?;
    let mut head = [0; 16];
    let read = read_at(&mut file, start, &mut head)?;
    let open: fn(File, u64) -> Opened = match head.get(..read).unwrap_or_default() {
        [b'w', b'v', b'p', b'k', ..] => wavpack::open,
        [b'M', b'A', b'C', b' ' | b'F', ..] => ape::open,
        [b'D', b'S', b'D', b' ', ..] => dsd::open_dsf,
        [b'F', b'R', b'M', b'8', .., b'D', b'S', b'D', b' '] => dsd::open_dff,
        _ => return Ok(None),
    };
    // The libraries are given any bytes at all.
    let opened = catch_unwind(AssertUnwindSafe(|| open(file, start)));
    let (info, parts) =
        opened.unwrap_or_else(|_| Err(OpenError::Malformed("its header is wrong".to_owned())))?;
    Ok(Some(PartsDecoder {
        info,
        parts,
        samples: Samples::Int(Vec::new()),
        position: 0,
        decoded_frames: 0,
        ended: false,
        faults: FaultLog::default(),
        non_finite: None,
    }))
}

impl PartsDecoder {
    pub fn info(&self) -> &StreamInfo {
        &self.info
    }

    pub fn next_block(&mut self) -> Option<Block<'_>> {
        for _ in 0..MAX_WITHOUT_AUDIO {
            if self.ended {
                return None;
            }
            let (parts, samples) = (&mut self.parts, &mut self.samples);
            let part = catch_unwind(AssertUnwindSafe(|| parts.next(samples)));
            match part {
                Ok(Part::Audio { frames: 0 }) => {}
                Ok(Part::Audio { frames }) => {
                    let start = self.position;
                    if let Samples::Float(channels) = &self.samples {
                        note_non_finite(&mut self.non_finite, start, channels);
                    }
                    self.position = start.saturating_add(frames as u64);
                    self.decoded_frames += frames as u64;
                    return Some(Block {
                        start,
                        frames,
                        samples: &self.samples,
                    });
                }
                Ok(Part::Lost { frames }) => {
                    let start = self.position;
                    let end = start.saturating_add(frames);
                    self.faults
                        .push(DecodeFault::Gap(FrameRange { start, end }));
                    self.position = end;
                }
                Ok(Part::Stray) => self.corrupt_packet(),
                Ok(Part::End) => self.ended = true,
                Err(_) => {
                    self.corrupt_packet();
                    self.ended = true;
                }
            }
        }
        self.corrupt_packet();
        self.ended = true;
        None
    }

    fn corrupt_packet(&mut self) {
        self.faults
            .push(DecodeFault::CorruptPacket { at: self.position });
    }

    pub fn finish(mut self) -> Outcome {
        if let Some((first_at, count)) = self.non_finite {
            self.faults
                .push_always(DecodeFault::NonFinite { first_at, count });
        }
        let decoded = self.position;
        let declared = self.info.declared_frames;
        if let Some(expected) = declared.filter(|expected| decoded < *expected) {
            self.faults
                .push_always(DecodeFault::Truncated { expected, decoded });
        }
        let whole = self.ended && declared == Some(self.decoded_frames) && self.faults.is_empty();
        let (faults, faults_omitted) = self.faults.into_parts();
        Outcome {
            checksum: if whole && self.parts.is_summed() {
                Checksum::Match
            } else {
                Checksum::Absent
            },
            decoded_frames: self.decoded_frames,
            faults,
            faults_omitted,
        }
    }
}

/// Reads what there is at a position, which may be less than asked for.
pub(crate) fn read_at(file: &mut File, at: u64, buf: &mut [u8]) -> std::io::Result<usize> {
    file.seek(SeekFrom::Start(at))?;
    let mut read = 0;
    while let Some(rest) = buf.get_mut(read..).filter(|rest| !rest.is_empty()) {
        match file.read(rest) {
            Ok(0) => break,
            Ok(n) => read += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(read)
}

/// The most zeros passed over after a tag.
const MAX_PADDING: usize = 1 << 16;

/// Where the audio starts after an ID3v2 tag, and the zeros that some
/// programs leave behind it.
fn after_tag(file: &mut File) -> std::io::Result<u64> {
    let mut head = [0; 10];
    read_at(file, 0, &mut head)?;
    let [b'I', b'D', b'3', _, _, flags, a, b, c, d] = head else {
        return Ok(0);
    };
    let size = [a, b, c, d]
        .iter()
        .fold(0, |size, byte| (size << 7) | u64::from(byte & 0x7F));
    let footer = if flags & 0x10 != 0 { 10 } else { 0 };
    let end = 10 + size + footer;
    let mut padding = vec![0; MAX_PADDING];
    let read = read_at(file, end, &mut padding)?;
    let zeros = padding.iter().take(read).take_while(|byte| **byte == 0);
    Ok(end + zeros.count() as u64)
}

impl Samples {
    /// Replaces the contents with interleaved integers. Returns the frames.
    pub(crate) fn fill_ints(
        &mut self,
        channels: usize,
        samples: impl Iterator<Item = i32>,
    ) -> usize {
        let mut out = match std::mem::replace(self, Self::Int(Vec::new())) {
            Self::Int(out) => out,
            Self::Float(_) => Vec::new(),
        };
        let frames = split(&mut out, channels, samples);
        *self = Self::Int(out);
        frames
    }

    /// The same with floats.
    pub(crate) fn fill_floats(
        &mut self,
        channels: usize,
        samples: impl Iterator<Item = f32>,
    ) -> usize {
        let mut out = match std::mem::replace(self, Self::Int(Vec::new())) {
            Self::Float(out) => out,
            Self::Int(_) => Vec::new(),
        };
        let frames = split(&mut out, channels, samples);
        *self = Self::Float(out);
        frames
    }
}

/// Puts whole frames of interleaved samples into one vector per channel.
fn split<T>(out: &mut Vec<Vec<T>>, channels: usize, samples: impl Iterator<Item = T>) -> usize {
    out.resize_with(channels, Vec::new);
    out.iter_mut().for_each(Vec::clear);
    let mut count = 0;
    let mut samples = samples.peekable();
    while samples.peek().is_some() {
        for channel in out.iter_mut() {
            if let Some(sample) = samples.next() {
                channel.push(sample);
                count += 1;
            }
        }
    }
    let frames = count / channels.max(1);
    out.iter_mut().for_each(|c| c.truncate(frames));
    frames
}
