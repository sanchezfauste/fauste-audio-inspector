//! DSD in its two containers, converted to PCM: DSF and DSDIFF.

use std::fs::File;

use fi_dsp::Decimator;
use fi_model::{Codec, StreamInfo};

use crate::parts::{Opened, Part, Parts, read_at};
use crate::{OpenError, Samples, Variant};

const MAX_CHANNELS: u32 = 6;
/// Bytes of each channel read at a time, at least.
const PIECE: u64 = 4096;
/// The largest block of a DSF accepted; they are of 4096 bytes.
const MAX_BLOCK: u64 = 1 << 20;
/// The largest list of properties of a DSDIFF accepted.
const MAX_PROPERTIES: u64 = 1 << 16;

/// Where the audio is.
struct Layout {
    channels: u32,
    rate: u32,
    /// Bytes of each channel that the file declares.
    declared: u64,
    start: u64,
    /// The bytes of a channel that go together, one channel after another.
    /// 1 in DSDIFF.
    block: u64,
    /// The first bit in time is the least significant.
    reversed: bool,
}

struct Dsd {
    file: File,
    layout: Layout,
    /// Bytes of each channel read, and how many there are.
    read: u64,
    held: u64,
    decimators: Vec<Decimator>,
    piece: Vec<u8>,
    channel: Vec<u8>,
}

fn malformed() -> OpenError {
    OpenError::Malformed("its header is wrong".to_owned())
}

pub(crate) fn open_dsf(mut file: File, start: u64) -> Opened {
    let mut h = [0; 92];
    if read_at(&mut file, start, &mut h)? < h.len() {
        return Err(malformed());
    }
    let word = |at: usize| {
        let bytes = h.get(at..at + 4).and_then(|b| b.try_into().ok());
        bytes.map_or(0, u32::from_le_bytes)
    };
    let long = |at: usize| u64::from(word(at)) | (u64::from(word(at + 4)) << 32);
    let block = u64::from(word(72));
    let bits = word(60);
    if h.get(28..32) != Some(b"fmt ")
        || h.get(80..84) != Some(b"data")
        || long(32) != 52
        || word(44) != 0
        || !(1..=MAX_BLOCK).contains(&block)
        || !matches!(bits, 1 | 8)
    {
        return Err(malformed());
    }
    let layout = Layout {
        channels: word(52),
        rate: word(56),
        declared: long(64) / 8,
        start: start + 92,
        block,
        reversed: bits == 1,
    };
    opened(file, layout)
}

/// The name and the size of a chunk of a DSDIFF, and where its content is.
fn chunk(file: &mut File, at: u64) -> Result<Option<([u8; 4], u64, u64)>, OpenError> {
    let mut h = [0; 12];
    if read_at(file, at, &mut h)? < h.len() {
        return Ok(None);
    }
    let [a, b, c, d, size @ ..] = h;
    Ok(Some(([a, b, c, d], u64::from_be_bytes(size), at + 12)))
}

pub(crate) fn open_dff(mut file: File, start: u64) -> Opened {
    let (mut rate, mut channels) = (0, 0);
    let mut at = start + 16;
    while let Some((id, size, body)) = chunk(&mut file, at)? {
        let end = body.saturating_add(size).saturating_add(size % 2);
        match &id {
            b"PROP" if size <= MAX_PROPERTIES => {
                // After "SND ".
                let mut at = body + 4;
                while at < end
                    && let Some((id, size, body)) = chunk(&mut file, at)?
                {
                    let mut value = [0; 4];
                    read_at(&mut file, body, &mut value)?;
                    let [a, b, _, _] = value;
                    match &id {
                        b"FS  " => rate = u32::from_be_bytes(value),
                        b"CHNL" => channels = u32::from(u16::from_be_bytes([a, b])),
                        b"CMPR" if &value != b"DSD " => {
                            return Err(OpenError::Variant(Variant::CompressedDsd));
                        }
                        _ => {}
                    }
                    at = body.saturating_add(size).saturating_add(size % 2);
                }
            }
            b"DST " => return Err(OpenError::Variant(Variant::CompressedDsd)),
            b"DSD " => {
                let layout = Layout {
                    channels,
                    rate,
                    declared: size / u64::from(channels.max(1)),
                    start: body,
                    block: 1,
                    reversed: false,
                };
                return opened(file, layout);
            }
            _ => {}
        }
        at = end;
    }
    Err(OpenError::NoAudio)
}

fn opened(file: File, layout: Layout) -> Opened {
    if !(1..=MAX_CHANNELS).contains(&layout.channels) {
        return Err(malformed());
    }
    let decimators: Option<Vec<Decimator>> = (0..layout.channels)
        .map(|_| Decimator::new(layout.rate))
        .collect();
    let decimators = decimators.ok_or_else(malformed)?;
    let first = decimators.first().ok_or_else(malformed)?;
    let bytes_per_sample = first.bytes_per_sample() as u64;
    let info = StreamInfo {
        codec: Codec::Dsd { rate: layout.rate },
        sample_rate: first.rate(),
        channels: layout.channels as u16,
        format: None,
        declared_frames: Some(layout.declared / bytes_per_sample),
    };
    if layout.declared == 0 {
        return Err(OpenError::NoAudio);
    }
    // Only whole groups of blocks can be told apart.
    let group = layout.block * u64::from(layout.channels);
    let stored = file.metadata()?.len().saturating_sub(layout.start);
    let whole = layout.declared / layout.block;
    let rest = layout.declared % layout.block;
    // Some files end where the audio does, without the padding of the last
    // channel.
    let last = match rest {
        0 => 0,
        rest => layout.block * u64::from(layout.channels - 1) + rest,
    };
    let needed = whole.checked_mul(group).and_then(|n| n.checked_add(last));
    let held = if needed.is_some_and(|needed| stored >= needed) {
        layout.declared
    } else {
        (stored / group * layout.block).min(layout.declared)
    };
    let dsd = Dsd {
        file,
        layout,
        read: 0,
        held,
        decimators,
        piece: Vec::new(),
        channel: Vec::new(),
    };
    Ok((info, Box::new(dsd)))
}

impl Parts for Dsd {
    fn next(&mut self, samples: &mut Samples) -> Part {
        if self.read >= self.held {
            return Part::End;
        }
        let Layout {
            channels, block, ..
        } = self.layout;
        let channels = channels as usize;
        let groups = (PIECE / block)
            .max(1)
            .min((self.held - self.read).div_ceil(block));
        let bytes = (groups * block) as usize;
        self.piece.resize(bytes * channels, 0);
        let at = self.layout.start + self.read * channels as u64;
        let Ok(read) = read_at(&mut self.file, at, &mut self.piece) else {
            return Part::End;
        };
        if let Some(padding) = self.piece.get_mut(read..).filter(|rest| !rest.is_empty()) {
            // The padding that the file may lack, and no more.
            let short = padding.len() as u64;
            if self.read + bytes as u64 <= self.held || short > self.read + bytes as u64 - self.held
            {
                return Part::End;
            }
            padding.fill(0);
        }
        let audio = (self.held - self.read).min(bytes as u64) as usize;
        self.read += bytes as u64;
        let mut out = match std::mem::replace(samples, Samples::Int(Vec::new())) {
            Samples::Float(out) => out,
            Samples::Int(_) => Vec::new(),
        };
        out.resize_with(channels, Vec::new);
        let block = block as usize;
        for (c, (out, decimator)) in out.iter_mut().zip(&mut self.decimators).enumerate() {
            self.channel.clear();
            for group in self.piece.chunks_exact(block * channels) {
                let own = group.get(c * block..(c + 1) * block).unwrap_or_default();
                self.channel.extend_from_slice(own);
            }
            self.channel.truncate(audio);
            if self.layout.reversed {
                for byte in &mut self.channel {
                    *byte = byte.reverse_bits();
                }
            }
            out.clear();
            decimator.push(&self.channel, out);
        }
        let frames = out.first().map_or(0, Vec::len);
        *samples = Samples::Float(out);
        Part::Audio { frames }
    }

    fn is_summed(&self) -> bool {
        false
    }
}
