//! Monkey's Audio, one frame at a time. Every frame starts afresh and
//! carries a sum of its audio.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};

use ape_decoder::{ApeDecoder, ApeError, ApeFileInfo, format};
use fi_model::{Codec, SampleFormat, StreamInfo};

use crate::parts::{Part, Parts, read_at};
use crate::{OpenError, Samples};

/// The fewest bytes a frame can take: its sum, and the state of its coder.
const MIN_FRAME: u64 = 8;

struct Ape {
    decoder: ApeDecoder<Whole>,
    layout: ApeFileInfo,
    len: u64,
    /// Where the audio should end.
    end: Option<u64>,
    next: u32,
}

/// A file whose reads are only short at its end, as the library expects.
struct Whole(File);

impl Read for Whole {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let at = self.0.stream_position()?;
        read_at(&mut self.0, at, buf)
    }
}

impl Seek for Whole {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(to)
    }
}

pub(crate) fn open(file: File, _start: u64) -> Result<(StreamInfo, Box<dyn Parts>), OpenError> {
    let len = file.metadata()?.len();
    let layout = format::parse(&mut BufReader::new(file.try_clone()?)).map_err(refused)?;
    let malformed = |what: &str| OpenError::Malformed(what.to_owned());
    let frames = u64::from(layout.header.total_frames);
    if frames > len / MIN_FRAME || frames > layout.seek_table.len() as u64 {
        return Err(malformed("it states more audio than it can hold"));
    }
    let decoder = ApeDecoder::new(Whole(file)).map_err(refused)?;
    let info = decoder.info();
    if info.total_samples == 0 {
        return Err(OpenError::NoAudio);
    }
    let depth = info.bits_per_sample;
    if info.sample_rate == 0 || !matches!(depth, 8 | 16 | 24 | 32) {
        return Err(malformed("its header is wrong"));
    }
    let info = StreamInfo {
        codec: Codec::MonkeysAudio,
        sample_rate: info.sample_rate,
        channels: info.channels,
        format: Some(if info.is_floating_point {
            SampleFormat::Float
        } else {
            SampleFormat::Int { bits: depth as u8 }
        }),
        declared_frames: Some(info.total_samples),
    };
    let audio = layout.ape_frame_data_bytes;
    let end = (audio > 0).then(|| layout.seek_byte(0).saturating_add(audio));
    let ape = Ape {
        decoder,
        layout,
        len,
        end,
        next: 0,
    };
    Ok((info, Box::new(ape)))
}

fn refused(error: ApeError) -> OpenError {
    match error {
        ApeError::Io(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
            OpenError::Malformed("it ends too early".to_owned())
        }
        ApeError::Io(e) => OpenError::Io(e),
        ApeError::UnsupportedVersion(_) => OpenError::Unsupported,
        error => OpenError::Malformed(error.to_string()),
    }
}

/// One sample, left-justified.
fn integer(bytes: &[u8], signed: bool) -> i32 {
    match *bytes {
        [a] if signed => i32::from_le_bytes([0, 0, 0, a]),
        // 8 bits are stored from 0 to 255.
        [a] => i32::from_le_bytes([0, 0, 0, a ^ 0x80]),
        [a, b] => i32::from_le_bytes([0, 0, a, b]),
        [a, b, c] => i32::from_le_bytes([0, a, b, c]),
        [a, b, c, d] => i32::from_le_bytes([a, b, c, d]),
        _ => 0,
    }
}

impl Ape {
    /// Whether the file holds the whole of a frame, `None` when its place
    /// makes no sense.
    fn holds(&self, frame: u32) -> Option<bool> {
        let start = self.layout.seek_byte(frame);
        let last = frame + 1 == self.layout.header.total_frames;
        let end = if last {
            self.end.unwrap_or(self.len)
        } else {
            self.layout.seek_byte(frame + 1)
        };
        if start >= self.len || (end > self.len && end >= start) {
            return Some(false);
        }
        (start >= self.layout.seek_byte(0) && end > start).then_some(true)
    }
}

impl Parts for Ape {
    fn next(&mut self, samples: &mut Samples) -> Part {
        let frame = self.next;
        if frame >= self.decoder.total_frames() {
            return Part::End;
        }
        self.next += 1;
        let frames = u64::from(self.layout.frame_block_count(frame));
        let bytes = match self.holds(frame) {
            Some(true) => self.decoder.decode_frame(frame),
            Some(false) => {
                self.next = u32::MAX;
                return Part::End;
            }
            None => return Part::Lost { frames },
        };
        let info = self.decoder.info();
        let channels = usize::from(info.channels);
        let size = usize::from(info.bits_per_sample / 8);
        let Some(bytes) = bytes
            .ok()
            .filter(|b| b.len() as u64 == frames * (channels * size) as u64)
        else {
            return Part::Lost { frames };
        };
        let mut word = [0; 4];
        let values = bytes.chunks_exact(size).map(|bytes| {
            let Some(word) = word.get_mut(..size) else {
                return 0;
            };
            word.copy_from_slice(bytes);
            if info.is_big_endian {
                word.reverse();
            }
            integer(word, info.is_signed_8bit)
        });
        Part::Audio {
            frames: if info.is_floating_point {
                samples.fill_floats(channels, values.map(|v| f32::from_bits(v as u32)))
            } else {
                samples.fill_ints(channels, values)
            },
        }
    }

    fn is_summed(&self) -> bool {
        true
    }
}
