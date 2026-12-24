//! WavPack, one block at a time. Every block states where it goes and
//! carries a sum of its audio.

use std::fs::File;

use fi_model::{Codec, SampleFormat, StreamInfo};
use wavicle::block::HEADER_LEN;
use wavicle::error::Scope;
use wavicle::format::MAX_BLOCK_SIZE;
use wavicle::{BlockHeader, DecodedStream, Error};

use crate::parts::{Opened, Part, Parts, read_at};
use crate::{OpenError, Samples, Variant};

const MAGIC: &[u8] = b"wvpk";

struct WavPack {
    file: File,
    len: u64,
    /// Where the next block should start.
    offset: u64,
    /// The number of the first frame, which is not 0 in a piece of a longer
    /// stream.
    origin: u64,
    /// How many frames have gone by.
    position: u64,
    declared: Option<u64>,
    channels: u16,
    rate: u32,
    float: bool,
    block: Vec<u8>,
    /// The place of a block whose own header states a wrong one.
    misplaced: Option<u64>,
    /// Audio that does not belong here was passed over.
    has_stray: bool,
}

/// How many blocks are tried for one that tells the format.
const TRIED: usize = 16;

pub(crate) fn open(file: File, start: u64) -> Opened {
    let len = file.metadata()?.len();
    let mut wavpack = WavPack {
        file,
        len,
        offset: start,
        origin: 0,
        position: 0,
        declared: None,
        channels: 0,
        rate: 0,
        float: false,
        block: Vec::new(),
        misplaced: None,
        has_stray: false,
    };
    // Blocks without audio may come first.
    let header = loop {
        let header = wavpack.header(wavpack.offset)?.map_err(refused)?;
        if header.block_samples > 0 {
            break header;
        }
        wavpack.offset += header.block_len() as u64;
    };
    if !(header.flags.initial_block() && header.flags.final_block()) {
        return Err(OpenError::Variant(Variant::MultichannelWavPack));
    }
    let mut first = wavpack.decode(wavpack.offset, &header);
    // What a damaged block says of its format is not to be trusted.
    let mut format = header;
    let mut from = wavpack.offset + 1;
    for _ in 0..TRIED {
        if !matches!(&first, Err(error) if is_damage(error)) {
            break;
        }
        let Some((at, next)) = wavpack.search(from) else {
            break;
        };
        from = at + 1;
        let decoded = wavpack.decode(at, &next);
        if decoded.is_ok() {
            (first, format) = (decoded, next);
        }
    }
    // The sum of a block does not cover its rate, so one that the next two do
    // not share is wrong.
    if format.block_index == header.block_index
        && let Some((at, second)) = wavpack.search(wavpack.offset + 1)
        && let Some((_, third)) = wavpack.search(at + 1)
        && second.flags.sample_rate() == third.flags.sample_rate()
        && second.flags.sample_rate() != format.flags.sample_rate()
    {
        first = wavpack.decode(at, &second);
        format = second;
    }
    wavpack.has_stray = false;
    let rate = match (format.flags.sample_rate(), &first) {
        (Some(rate), _) => rate,
        (None, Ok(first)) => first.sample_rate,
        (None, Err(_)) => 0,
    };
    // Damage in its first block does not stop a file from being read.
    if let Err(error) = first
        && !is_damage(&error)
    {
        return Err(refused(error));
    }
    let channels = u16::try_from(format.flags.output_channels()).unwrap_or(0);
    if rate == 0 || channels == 0 {
        return Err(OpenError::Malformed(
            "it does not state its sample rate".to_owned(),
        ));
    }
    let bits = format.flags.bytes_per_sample() * 8 - format.flags.output_shift().min(7);
    // The length is stated by the block that starts the stream.
    let declared = header.total_samples.filter(|_| header.block_index == 0);
    wavpack.origin = header.block_index;
    wavpack.declared = declared;
    wavpack.channels = channels;
    wavpack.rate = rate;
    wavpack.float = format.flags.is_float();
    let info = StreamInfo {
        codec: Codec::WavPack,
        sample_rate: rate,
        channels,
        format: Some(if wavpack.float {
            SampleFormat::Float
        } else {
            SampleFormat::Int { bits: bits as u8 }
        }),
        declared_frames: declared,
    };
    Ok((info, Box::new(wavpack)))
}

fn is_damage(error: &Error) -> bool {
    !matches!(error, Error::OutOfScope(_) | Error::NotYetImplemented(_))
}

fn refused(error: Error) -> OpenError {
    match error {
        Error::OutOfScope(Scope::Dsd) => OpenError::Variant(Variant::DsdWavPack),
        Error::OutOfScope(Scope::Hybrid | Scope::CorrectionFile) => {
            OpenError::Variant(Variant::HybridWavPack)
        }
        Error::OutOfScope(_) => OpenError::Variant(Variant::MultichannelWavPack),
        Error::NotYetImplemented(_) | Error::UnsupportedVersion(_) => OpenError::Unsupported,
        error => OpenError::Malformed(error.to_string()),
    }
}

impl WavPack {
    fn header(&mut self, at: u64) -> std::io::Result<Result<BlockHeader, Error>> {
        let mut bytes = [0; HEADER_LEN];
        let read = read_at(&mut self.file, at, &mut bytes)?;
        Ok(BlockHeader::parse(bytes.get(..read).unwrap_or_default()))
    }

    fn decode(&mut self, at: u64, header: &BlockHeader) -> Result<DecodedStream, Error> {
        self.block.resize(header.block_len(), 0);
        let read = read_at(&mut self.file, at, &mut self.block).unwrap_or(0);
        wavicle::decode_stream(self.block.get(..read).unwrap_or_default())
    }

    /// Whether a header can be the one of a block of this stream that comes
    /// now or later.
    fn belongs(&self, header: &BlockHeader) -> bool {
        let end = header.block_index + u64::from(header.block_samples);
        header.block_index >= self.origin + self.position
            && self
                .declared
                .is_none_or(|declared| end <= self.origin + declared)
    }

    /// Whether a block goes right here though it states another place: what
    /// follows goes on after it.
    fn is_misplaced(&mut self, header: &BlockHeader) -> bool {
        let end = self.position + u64::from(header.block_samples);
        let next = self.offset + header.block_len() as u64;
        match self.header(next) {
            Ok(Ok(next)) if next.block_samples > 0 => next.block_index == self.origin + end,
            _ => self.declared == Some(end),
        }
    }

    /// The next block after `from` that belongs here: its place and header.
    fn search(&mut self, from: u64) -> Option<(u64, BlockHeader)> {
        let mut at = from;
        let mut bytes = vec![0; MAX_BLOCK_SIZE as usize];
        while at < self.len {
            let read = read_at(&mut self.file, at, &mut bytes).ok()?;
            let found: Vec<u64> = bytes
                .get(..read)?
                .windows(MAGIC.len())
                .enumerate()
                .filter(|(_, window)| *window == MAGIC)
                .map(|(i, _)| at + i as u64)
                .collect();
            for place in found {
                if let Ok(Ok(header)) = self.header(place)
                    && header.block_samples > 0
                {
                    if self.belongs(&header) {
                        return Some((place, header));
                    }
                    self.has_stray = true;
                }
            }
            // The mark may lie across two readings.
            at += (read.max(MAGIC.len()) - MAGIC.len() + 1) as u64;
        }
        None
    }
}

impl Parts for WavPack {
    fn next(&mut self, samples: &mut Samples) -> Part {
        let header = match self.header(self.offset) {
            Ok(Ok(header)) if header.block_samples == 0 => {
                self.offset += header.block_len() as u64;
                return Part::Audio { frames: 0 };
            }
            Ok(Ok(header)) if self.misplaced == Some(self.offset) => BlockHeader {
                block_index: self.origin + self.position,
                ..header
            },
            Ok(Ok(header))
                if header.block_index != self.origin + self.position
                    && self.is_misplaced(&header) =>
            {
                self.misplaced = Some(self.offset);
                return Part::Stray;
            }
            Ok(Ok(header)) if self.belongs(&header) => header,
            Ok(Ok(header)) => {
                self.offset += header.block_len() as u64;
                return Part::Stray;
            }
            _ => match self.search(self.offset + 1) {
                Some((place, header)) => {
                    self.offset = place;
                    header
                }
                None => {
                    self.offset = self.len;
                    return match std::mem::take(&mut self.has_stray) {
                        true => Part::Stray,
                        false => Part::End,
                    };
                }
            },
        };
        let missing = header.block_index - self.origin - self.position;
        if missing > 0 {
            self.position += missing;
            return Part::Lost { frames: missing };
        }
        let at = self.offset;
        let end = at + header.block_len() as u64;
        let frames = u64::from(header.block_samples);
        self.position += frames;
        if end > self.len {
            // Its size may be wrong, and the rest of the file after it.
            return match self.search(at + 1) {
                Some((place, _)) => {
                    self.offset = place;
                    Part::Lost { frames }
                }
                None => {
                    self.position -= frames;
                    self.offset = self.len;
                    Part::End
                }
            };
        }
        let decoded = self.decode(at, &header);
        self.offset = end;
        match decoded {
            Ok(decoded)
                if decoded.channels == u32::from(self.channels)
                    && decoded.sample_rate == self.rate
                    && decoded.is_float == self.float =>
            {
                let channels = usize::from(self.channels);
                let shift = 32 - decoded.bits_per_sample.clamp(1, 32);
                let values = decoded.samples.into_iter();
                Part::Audio {
                    frames: if self.float {
                        samples.fill_floats(channels, values.map(|v| f32::from_bits(v as u32)))
                    } else {
                        samples.fill_ints(channels, values.map(|v| v << shift))
                    },
                }
            }
            _ => {
                // Its header may be what is wrong, and with it where the
                // next one starts.
                if !matches!(self.header(end), Ok(Ok(_))) {
                    self.offset = at + 1;
                }
                Part::Lost { frames }
            }
        }
    }

    fn is_summed(&self) -> bool {
        true
    }
}
