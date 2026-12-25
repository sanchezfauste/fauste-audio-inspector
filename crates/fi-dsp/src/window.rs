//! Window functions.

use std::f64::consts::PI;

/// The periodic Hann window, for spectra.
pub fn hann(len: usize) -> Vec<f32> {
    let step = 2.0 * PI / len as f64;
    (0..len)
        .map(|n| (0.5 - 0.5 * (step * n as f64).cos()) as f32)
        .collect()
}

/// The sine window of MP3 and AAC.
pub fn sine(len: usize) -> Vec<f32> {
    (0..len).map(|n| half_sine(n, len) as f32).collect()
}

/// The power-sine window of Vorbis.
pub fn vorbis(len: usize) -> Vec<f32> {
    (0..len)
        .map(|n| (PI / 2.0 * half_sine(n, len).powi(2)).sin() as f32)
        .collect()
}

/// The Kaiser-Bessel-derived window; AAC uses `alpha` 4 for long blocks.
pub fn kbd(len: usize, alpha: f64) -> Vec<f32> {
    let half = len / 2;
    let kaiser = (0..=half).map(|n| {
        let x = 2.0 * n as f64 / half as f64 - 1.0;
        bessel_i0(PI * alpha * (1.0 - x * x).sqrt())
    });
    let sums: Vec<f64> = kaiser
        .scan(0.0, |sum, v| {
            *sum += v;
            Some(*sum)
        })
        .collect();
    let total = sums.last().copied().unwrap_or(1.0);
    let rise = sums.iter().take(half).map(|s| (s / total).sqrt() as f32);
    rise.clone().chain(rise.rev()).collect()
}

fn half_sine(n: usize, len: usize) -> f64 {
    (PI * (n as f64 + 0.5) / len as f64).sin()
}

/// The modified Bessel function of the first kind and order 0, as a series.
pub(crate) fn bessel_i0(x: f64) -> f64 {
    let quarter = x * x / 4.0;
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > sum * 1e-16 {
        term *= quarter / (k * k);
        sum += term;
        k += 1.0;
    }
    sum
}
