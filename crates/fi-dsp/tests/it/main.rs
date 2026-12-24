//! Integration tests of the transforms.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod checksum;
mod mdct;
mod mp3;
mod repetition;
mod spectrum;
mod window;

/// Repeatable Gaussian noise of unit variance.
pub fn noise(seed: u64, len: usize) -> Vec<f32> {
    let mut state = seed | 1;
    let mut uniform = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..len)
        .map(|_| (0..12).map(|_| uniform()).sum::<f64>() as f32 - 6.0)
        .collect()
}
