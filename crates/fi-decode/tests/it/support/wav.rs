//! A WAV writer.

use std::path::Path;

const PCM: u16 = 1;
const FLOAT: u16 = 3;
const EXTENSIBLE: u16 = 0xfffe;

/// Integer PCM of 16 or 24 bits; `channels` are right-justified.
pub fn wav_int(path: &Path, rate: u32, bits: u16, channels: &[Vec<i32>]) {
    let bytes = usize::from(bits / 8);
    write(path, rate, bits, PCM, channels, |v| {
        v.to_le_bytes()[..bytes].to_vec()
    });
}

pub fn wav_f32(path: &Path, rate: u32, channels: &[Vec<f32>]) {
    write(path, rate, 32, FLOAT, channels, |v| {
        v.to_le_bytes().to_vec()
    });
}

fn write<T: Copy>(
    path: &Path,
    rate: u32,
    bits: u16,
    tag: u16,
    channels: &[Vec<T>],
    encode: impl Fn(T) -> Vec<u8>,
) {
    let count = channels.len() as u16;
    let align = count * bits / 8;
    let mut data = Vec::new();
    for frame in 0..channels[0].len() {
        for channel in channels {
            data.extend(encode(channel[frame]));
        }
    }
    let extensible = count > 2;
    let mut fmt = Vec::new();
    fmt.extend((if extensible { EXTENSIBLE } else { tag }).to_le_bytes());
    fmt.extend(count.to_le_bytes());
    fmt.extend(rate.to_le_bytes());
    fmt.extend((rate * u32::from(align)).to_le_bytes());
    fmt.extend(align.to_le_bytes());
    fmt.extend(bits.to_le_bytes());
    if extensible {
        fmt.extend(22u16.to_le_bytes());
        fmt.extend(bits.to_le_bytes());
        fmt.extend(((1u32 << count) - 1).to_le_bytes());
        // The sub-format: the plain tag inside the standard media GUID.
        fmt.extend(tag.to_le_bytes());
        fmt.extend([0, 0, 0, 0, 0x10, 0, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]);
    }
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((4 + 8 + fmt.len() as u32 + 8 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend((fmt.len() as u32).to_le_bytes());
    out.extend(fmt);
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    std::fs::write(path, out).unwrap();
}
