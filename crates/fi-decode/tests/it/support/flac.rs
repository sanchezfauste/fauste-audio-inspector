//! A FLAC writer without compression, so that a test can damage a known
//! frame: fixed-size blocks of verbatim subframes with valid CRCs.

use md5::{Digest, Md5 as Md5Hash};

pub const BLOCK: usize = 4096;

#[derive(Debug, Clone, Copy)]
pub enum Md5 {
    Correct,
    Wrong,
    /// All zeros: the encoder left it out.
    Zero,
}

pub struct FlacFile {
    pub bytes: Vec<u8>,
    /// Where each frame starts in `bytes`.
    #[allow(dead_code)]
    pub frame_offsets: Vec<usize>,
}

/// `samples` are right-justified, one vector per channel; `bits` is 16 or 24.
pub fn flac(rate: u32, bits: u8, samples: &[Vec<i32>], md5: Md5) -> FlacFile {
    let total = samples[0].len();
    let mut bytes = Vec::new();
    bytes.extend(b"fLaC");
    // The last metadata block, of type STREAMINFO and 34 bytes.
    bytes.extend([0x80, 0, 0, 34]);
    bytes.extend((BLOCK as u16).to_be_bytes());
    bytes.extend((BLOCK as u16).to_be_bytes());
    bytes.extend([0; 6]); // frame sizes unknown
    let packed = (u64::from(rate) << 44)
        | ((samples.len() as u64 - 1) << 41)
        | ((u64::from(bits) - 1) << 36)
        | total as u64;
    bytes.extend(packed.to_be_bytes());
    bytes.extend(match md5 {
        Md5::Correct => digest(bits, samples),
        Md5::Wrong => [0x5a; 16],
        Md5::Zero => [0; 16],
    });
    let mut frame_offsets = Vec::new();
    for (number, start) in (0..total).step_by(BLOCK).enumerate() {
        frame_offsets.push(bytes.len());
        let end = (start + BLOCK).min(total);
        let block: Vec<&[i32]> = samples.iter().map(|c| &c[start..end]).collect();
        bytes.extend(frame(number as u8, bits, &block));
    }
    FlacFile {
        bytes,
        frame_offsets,
    }
}

/// One frame; `number` is below 128.
pub fn frame(number: u8, bits: u8, channels: &[&[i32]]) -> Vec<u8> {
    let size = channels[0].len();
    let mut out = vec![0xff, 0xf8];
    // Block size: 4096 has a code of its own, others are written out. The
    // sample rate is the stream's.
    out.push(if size == BLOCK { 0xc0 } else { 0x70 });
    let depth = match bits {
        16 => 0b100,
        24 => 0b110,
        _ => panic!("the writer knows 16 and 24 bits"),
    };
    out.push(((channels.len() as u8 - 1) << 4) | (depth << 1));
    out.push(number);
    if size != BLOCK {
        out.extend((size as u16 - 1).to_be_bytes());
    }
    out.push(crc(&out, 0x07, 8) as u8);
    for channel in channels {
        out.push(0x02); // verbatim, no wasted bits
        for v in *channel {
            out.extend(&v.to_be_bytes()[4 - usize::from(bits / 8)..]);
        }
    }
    let crc = crc(&out, 0x8005, 16);
    out.extend(crc.to_be_bytes());
    out
}

fn digest(bits: u8, samples: &[Vec<i32>]) -> [u8; 16] {
    let mut hash = Md5Hash::new();
    for i in 0..samples[0].len() {
        for channel in samples {
            hash.update(&channel[i].to_le_bytes()[..usize::from(bits / 8)]);
        }
    }
    hash.finalize().into()
}

/// CRC of `width` bits, most significant bit first, starting at 0.
fn crc(data: &[u8], poly: u16, width: u32) -> u16 {
    let top = 1u16 << (width - 1);
    let mask = if width == 16 { 0xffff } else { 0xff };
    data.iter().fold(0, |crc, byte| {
        (0..8).fold(crc ^ (u16::from(*byte) << (width - 8)), |crc, _| {
            let shifted = (crc << 1) & mask;
            if crc & top != 0 {
                shifted ^ poly
            } else {
                shifted
            }
        })
    })
}
