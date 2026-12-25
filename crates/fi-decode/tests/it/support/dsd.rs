//! DSD files made by a second-order modulator.

/// One bit per sample, most significant bit first, from a signal within ±0.5.
pub fn modulated(samples: usize, signal: impl Fn(usize) -> f64) -> Vec<u8> {
    let (mut first, mut second) = (0.0, 0.0);
    let mut bytes = vec![0u8; samples / 8];
    for i in 0..samples / 8 * 8 {
        let out = if second >= 0.0 { 1.0 } else { -1.0 };
        if out > 0.0 {
            bytes[i / 8] |= 0x80 >> (i % 8);
        }
        first += signal(i) - out;
        second += first - 2.0 * out;
    }
    bytes
}

/// A DSF file: blocks of 4096 bytes for each channel, padded at the end.
pub fn dsf(rate: u32, channels: &[Vec<u8>]) -> Vec<u8> {
    let bytes = channels[0].len();
    let groups = bytes.div_ceil(4096);
    let data = (groups * 4096 * channels.len()) as u64;
    let mut out = b"DSD ".to_vec();
    for value in [28, 92 + data, 0] {
        out.extend(value.to_le_bytes());
    }
    out.extend(b"fmt ");
    out.extend(52u64.to_le_bytes());
    let count = channels.len() as u32;
    for value in [1, 0, count, count, rate, 1] {
        out.extend(u32::to_le_bytes(value));
    }
    out.extend((bytes as u64 * 8).to_le_bytes());
    out.extend(4096u32.to_le_bytes());
    out.extend([0; 4]);
    out.extend(b"data");
    out.extend((data + 12).to_le_bytes());
    for group in 0..groups {
        for channel in channels {
            let block = &channel[group * 4096..bytes.min((group + 1) * 4096)];
            out.extend(block.iter().map(|b| b.reverse_bits()));
            out.resize(out.len() + 4096 - block.len(), 0);
        }
    }
    out
}

/// A DSDIFF file, with `compression` as its type of audio.
pub fn dff(rate: u32, channels: &[Vec<u8>], compression: &[u8; 4]) -> Vec<u8> {
    let chunk = |id: &[u8; 4], body: &[u8]| {
        let mut out = id.to_vec();
        out.extend((body.len() as u64).to_be_bytes());
        out.extend(body);
        out.resize(out.len() + body.len() % 2, 0);
        out
    };
    let mut count = (channels.len() as u16).to_be_bytes().to_vec();
    count.extend(b"SLFTSRGTC   LFE LS  RS  ".iter().take(4 * channels.len()));
    let mut prop = b"SND ".to_vec();
    prop.extend(chunk(b"FS  ", &rate.to_be_bytes()));
    prop.extend(chunk(b"CHNL", &count));
    prop.extend(chunk(
        b"CMPR",
        &[compression.as_slice(), b"\x00\x00"].concat(),
    ));
    let audio: Vec<u8> = (0..channels[0].len())
        .flat_map(|i| channels.iter().map(move |c| c[i]))
        .collect();
    let mut body = b"DSD ".to_vec();
    body.extend(chunk(b"FVER", &0x0105_0000u32.to_be_bytes()));
    body.extend(chunk(b"PROP", &prop));
    body.extend(chunk(b"DSD ", &audio));
    chunk(b"FRM8", &body)
}
