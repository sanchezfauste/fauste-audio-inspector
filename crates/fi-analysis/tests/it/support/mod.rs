//! Synthetic music, and a codec that leaves its traces in it. Samples are
//! `f32` with full scale at 1, as the detectors take them.

use std::f64::consts::{PI, TAU};

use fi_analysis::Part;
use fi_dsp::{Mdct, kbd};

pub const RATE: u32 = 44_100;

pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    /// Even over 0..1.
    pub fn even(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn gauss(&mut self) -> f64 {
        (0..12).map(|_| self.even()).sum::<f64>() - 6.0
    }
}

/// Decaying harmonic notes over noise that follows the beat, with content up
/// to the highest frequency.
pub fn music(seed: u64, rate: u32, frames: usize) -> Vec<Vec<f32>> {
    let mut random = Random::new(seed);
    let beat = 0.25 + 0.3 * random.even();
    let notes: Vec<f64> = (0..8)
        .map(|_| 110.0 * (1.0 + 3.0 * random.even()))
        .collect();
    let mut state = [0.0; 2];
    let mut out = vec![Vec::new(); 2];
    for n in 0..frames {
        let t = n as f64 / f64::from(rate);
        let since = t % beat;
        let note = notes[(t / beat) as usize % notes.len()];
        let tone: f64 = (1..30)
            .map(f64::from)
            .filter(|k| note * k < f64::from(rate) * 0.45)
            .map(|k| (TAU * note * k * t).sin() / k)
            .sum();
        let common = random.gauss();
        for (c, channel) in out.iter_mut().enumerate() {
            let noise = 0.02 * (0.6 * common + 0.8 * random.gauss());
            state[c] = 0.4 * state[c] + noise * (0.3 + (-10.0 * since).exp());
            let level = 0.15 * (-3.0 * since).exp() * (0.7 + 0.3 * c as f64);
            channel.push((tone * level + state[c]) as f32);
        }
    }
    out
}

/// Rounds to 16 bits.
pub fn rounded(mut channels: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    for v in channels.iter_mut().flatten() {
        *v = (*v * 32_768.0).round().clamp(-32_768.0, 32_767.0) / 32_768.0;
    }
    channels
}

/// Codes and decodes with the long blocks of AAC. Each band of 16 lines is
/// quantised with a step in proportion to its level, which leaves the weak
/// lines at zero.
pub fn coded(channels: &[Vec<f32>], coarseness: f32) -> Vec<Vec<f32>> {
    const LINES: usize = 1024;
    let window = kbd(2 * LINES, 4.0);
    let scale = (2.0 / LINES as f64).sqrt();
    // cos(pi / 4096 * m) for the arguments of the transform.
    let cosine: Vec<f32> = (0..8 * LINES)
        .map(|m| ((PI * m as f64 / (4 * LINES) as f64).cos() * scale) as f32)
        .collect();
    let mut mdct = Mdct::new(&window);
    let code = |channel: &Vec<f32>| {
        let mut out = vec![0.0; channel.len()];
        let mut lines = vec![0.0; LINES];
        for start in (0..channel.len().saturating_sub(2 * LINES)).step_by(LINES) {
            mdct.transform(&channel[start..start + 2 * LINES], &mut lines);
            for band in lines.chunks_mut(16) {
                let power = band.iter().map(|v| v * v).sum::<f32>() / 16.0;
                let step = coarseness * power.sqrt() + 1e-9;
                band.iter_mut()
                    .for_each(|v| *v = (*v / step).round() * step);
            }
            let used: Vec<(usize, f32)> = lines
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, v)| *v != 0.0)
                .collect();
            for (n, w) in window.iter().enumerate() {
                let phase = 2 * n + 1 + LINES;
                let sum: f32 = used
                    .iter()
                    .map(|(k, v)| v * cosine[phase * (2 * k + 1) % (8 * LINES)])
                    .sum();
                out[start + n] += sum * w;
            }
        }
        out
    };
    channels.iter().map(code).collect()
}

/// Parts of a track, `step` frames apart.
pub fn parts(channels: &[Vec<f32>], step: usize) -> Vec<Part> {
    let frames = channels[0].len();
    (0..=frames - Part::FRAMES)
        .step_by(step)
        .map(|start| Part {
            start: start as u64,
            channels: channels
                .iter()
                .map(|c| c[start..start + Part::FRAMES].to_vec())
                .collect(),
        })
        .collect()
}

/// A steep low-pass at `hz`, 240 Hz wide at 44.1 kHz and 90 dB deep.
pub fn low_pass(channels: &[Vec<f32>], rate: u32, hz: f64) -> Vec<Vec<f32>> {
    const TAPS: usize = 1023;
    let cut = hz / f64::from(rate);
    let filter: Vec<f32> = (0..TAPS)
        .map(|n| {
            let t = n as f64 - (TAPS / 2) as f64;
            let sinc = if t == 0.0 {
                2.0 * cut
            } else {
                (TAU * cut * t).sin() / (PI * t)
            };
            let phase = TAU * n as f64 / (TAPS - 1) as f64;
            let blackman = 0.42 - 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos();
            (sinc * blackman) as f32
        })
        .collect();
    let filtered = |c: &Vec<f32>| {
        let padded = [&[0.0; TAPS / 2][..], c, &[0.0; TAPS / 2]].concat();
        let sum = |w: &[f32]| w.iter().zip(&filter).map(|(a, b)| a * b).sum();
        padded.windows(TAPS).map(sum).collect()
    };
    channels.iter().map(filtered).collect()
}

/// Twice the sample rate, with nothing new above the old highest frequency.
pub fn doubled(channels: &[Vec<f32>], rate: u32) -> Vec<Vec<f32>> {
    let stuffed: Vec<Vec<f32>> = channels
        .iter()
        .map(|c| c.iter().flat_map(|v| [2.0 * v, 0.0]).collect())
        .collect();
    low_pass(&stuffed, 2 * rate, 0.48 * f64::from(rate))
}

/// Writes a WAV of 16 or 24 bits; 24 bits get the exact value of the sample.
pub fn wav(path: &std::path::Path, rate: u32, bits: u16, channels: &[Vec<f32>]) {
    let full = f64::from(1u32 << (bits - 1));
    let bytes = usize::from(bits / 8);
    let mut data: Vec<u8> = Vec::new();
    for n in 0..channels[0].len() {
        for channel in channels {
            let v = (f64::from(channel[n]) * full)
                .round()
                .clamp(-full, full - 1.0) as i32;
            data.extend(&v.to_le_bytes()[..bytes]);
        }
    }
    let align = channels.len() as u32 * u32::from(bits / 8);
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0");
    out.extend((channels.len() as u16).to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * align).to_le_bytes());
    out.extend((align as u16).to_le_bytes());
    out.extend(bits.to_le_bytes());
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    std::fs::write(path, out).unwrap();
}
