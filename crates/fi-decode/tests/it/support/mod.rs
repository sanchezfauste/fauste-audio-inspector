//! Writers for test files, and a decoder that collects a whole file.

pub mod dsd;
pub mod flac;
pub mod wav;

use std::path::{Path, PathBuf};

use fi_decode::{Decoder, Outcome, Samples};
use fi_model::{DecodeFault, StreamInfo};

/// Decodes a whole file. Blocks must follow each other, except where a gap
/// was reported.
pub fn decode_all(path: &Path) -> (StreamInfo, Samples, Outcome) {
    let mut decoder = Decoder::open(path).unwrap();
    let info = decoder.info().clone();
    let mut all: Option<Samples> = None;
    let mut starts = Vec::new();
    while let Some(block) = decoder.next_block() {
        starts.push((block.start, block.frames as u64));
        match (&mut all, block.samples) {
            (None, samples) => all = Some(samples.clone()),
            (Some(Samples::Int(all)), Samples::Int(new)) => {
                assert_eq!(all.len(), new.len());
                all.iter_mut().zip(new).for_each(|(a, n)| a.extend(n));
            }
            (Some(Samples::Float(all)), Samples::Float(new)) => {
                assert_eq!(all.len(), new.len());
                all.iter_mut().zip(new).for_each(|(a, n)| a.extend(n));
            }
            _ => panic!("the sample type changed inside a file"),
        }
    }
    let outcome = decoder.finish();
    let mut expected = 0;
    for (start, frames) in starts {
        if start != expected {
            let gap = outcome
                .faults
                .iter()
                .any(|f| matches!(f, DecodeFault::Gap(r) if r.start == expected && r.end == start));
            assert!(gap, "a jump from {expected} to {start} was not reported");
        }
        expected = start + frames;
    }
    (info, all.unwrap_or(Samples::Int(Vec::new())), outcome)
}

pub fn ints(samples: &Samples) -> &Vec<Vec<i32>> {
    match samples {
        Samples::Int(channels) => channels,
        Samples::Float(_) => panic!("expected integer samples"),
    }
}

pub fn floats(samples: &Samples) -> &Vec<Vec<f32>> {
    match samples {
        Samples::Float(channels) => channels,
        Samples::Int(_) => panic!("expected float samples"),
    }
}

/// Right-justified values as the decoder gives them.
pub fn justified(channels: &[Vec<i32>], bits: u32) -> Vec<Vec<i32>> {
    channels
        .iter()
        .map(|c| c.iter().map(|v| v << (32 - bits)).collect())
        .collect()
}

/// A committed test file (see `tests/fixtures/README.md`).
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Repeatable noise over the full range of `bits`, right-justified.
pub fn noise(seed: u64, bits: u8, channels: usize, frames: usize) -> Vec<Vec<i32>> {
    let mut state = seed | 1;
    let mut next = || {
        // xorshift64
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state as i32) >> (32 - u32::from(bits))
    };
    (0..channels)
        .map(|_| (0..frames).map(|_| next()).collect())
        .collect()
}
