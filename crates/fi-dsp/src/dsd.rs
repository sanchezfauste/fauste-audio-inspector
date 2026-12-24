//! DSD to PCM: one-bit samples at several megahertz, filtered and decimated
//! to 88.2 or 96 kHz (phase 4 spec, §4).
//!
//! The first filter reads whole bytes through tables. The rest halve the
//! rate, and only the last one has to be steep.

use std::f64::consts::PI;

use crate::window::bessel_i0;

/// The result is flat up to this share of its Nyquist frequency: 36 kHz of 44.1.
const PASS: f64 = 36.0 / 44.1;
/// How far down everything that would alias is, with a margin over 100 dB.
const REJECTION_DB: f64 = 110.0;
/// One-bit samples in a byte, and the decimation of the first filter.
const BYTE: usize = 8;

/// Turns the bytes of one channel into PCM.
pub struct Decimator {
    rate: u32,
    first: FromBits,
    halves: Vec<Half>,
    stage: Vec<f32>,
    next: Vec<f32>,
}

impl Decimator {
    /// `None` for a rate that is not DSD64 to DSD1024, of the families of
    /// 44.1 or 48 kHz.
    pub fn new(dsd_rate: u32) -> Option<Self> {
        let rate = [88_200, 96_000]
            .into_iter()
            .find(|rate| dsd_rate.is_multiple_of(*rate))?;
        let factor = dsd_rate / rate;
        if !factor.is_power_of_two() || !(32..=512).contains(&factor) {
            return None;
        }
        let nyquist = f64::from(rate) / 2.0;
        // What a filter lets through must not land, once decimated, below
        // the Nyquist frequency of the result.
        let taps =
            |input: f64, output: f64| low_pass(PASS * nyquist / input, (output - nyquist) / input);
        let mut input = f64::from(dsd_rate);
        let mut output = input / BYTE as f64;
        let first = FromBits::new(taps(input, output));
        let mut halves = Vec::new();
        while output > f64::from(rate) {
            input = output;
            output /= 2.0;
            halves.push(Half::new(&taps(input, output)));
        }
        Some(Self {
            rate,
            first,
            halves,
            stage: Vec::new(),
            next: Vec::new(),
        })
    }

    /// The rate of the result.
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Bytes of DSD for each sample of the result.
    pub fn bytes_per_sample(&self) -> usize {
        1 << self.halves.len()
    }

    /// Adds the samples that `bytes` complete, with the first bit in time in
    /// the most significant place.
    pub fn push(&mut self, bytes: &[u8], out: &mut Vec<f32>) {
        self.stage.clear();
        self.first.push(bytes, &mut self.stage);
        for half in &mut self.halves {
            self.next.clear();
            half.push(&self.stage, &mut self.next);
            std::mem::swap(&mut self.stage, &mut self.next);
        }
        out.extend_from_slice(&self.stage);
    }
}

/// A linear-phase low-pass filter with a gain of 1, by the Kaiser window.
/// The edges are fractions of the sample rate. Its length is a multiple of 8.
fn low_pass(pass: f64, stop: f64) -> Vec<f64> {
    let width = 2.0 * PI * (stop - pass);
    let len = ((REJECTION_DB - 8.0) / (2.285 * width)).ceil() as usize + 1;
    let len = len.next_multiple_of(BYTE);
    let beta = 0.1102 * (REJECTION_DB - 8.7);
    let middle = (len - 1) as f64 / 2.0;
    let cutoff = pass + stop;
    let taps: Vec<f64> = (0..len)
        .map(|n| {
            // Never 0: the length is even.
            let t = n as f64 - middle;
            let r = t / middle;
            (PI * cutoff * t).sin() / t * bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt())
        })
        .collect();
    let sum: f64 = taps.iter().sum();
    taps.iter().map(|t| t / sum).collect()
}

/// The filter that reads bits: one table for each byte of its window, with
/// what each value of that byte adds.
struct FromBits {
    tables: Vec<[f32; 256]>,
    /// The bytes of the window, oldest first.
    window: Vec<u8>,
}

impl FromBits {
    fn new(taps: Vec<f64>) -> Self {
        let tables: Vec<[f32; 256]> = taps
            .chunks(BYTE)
            .map(|taps| {
                std::array::from_fn(|byte| {
                    let signed = taps.iter().enumerate().map(|(bit, tap)| {
                        if byte & (0x80 >> bit) != 0 {
                            *tap
                        } else {
                            -*tap
                        }
                    });
                    signed.sum::<f64>() as f32
                })
            })
            .collect();
        Self {
            // As many ones as zeros: silence before the start.
            window: vec![0x69; tables.len()],
            tables,
        }
    }

    fn push(&mut self, bytes: &[u8], out: &mut Vec<f32>) {
        let len = self.tables.len();
        self.window.extend_from_slice(bytes);
        out.extend(self.window.windows(len).skip(1).map(|window| {
            let parts = self.tables.iter().zip(window);
            parts
                .filter_map(|(table, byte)| table.get(usize::from(*byte)))
                .sum::<f32>()
        }));
        self.window.drain(..bytes.len());
    }
}

/// A filter that halves the rate.
struct Half {
    taps: Vec<f32>,
    /// The end of the audio already seen, and what is new.
    window: Vec<f32>,
    /// The next result is one sample further on.
    odd: bool,
}

/// Samples added at the same time.
const LANES: usize = 8;

impl Half {
    fn new(taps: &[f64]) -> Self {
        Self {
            taps: taps.iter().map(|t| *t as f32).collect(),
            window: vec![0.0; taps.len() - 1],
            odd: true,
        }
    }

    fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        self.window.extend_from_slice(input);
        let len = self.taps.len();
        let from = usize::from(self.odd);
        let windows = self.window.windows(len).skip(from).step_by(2);
        out.extend(windows.map(|window| dot(window, &self.taps)));
        self.odd ^= !input.len().is_multiple_of(2);
        self.window.drain(..input.len());
    }
}

/// The length of both is a multiple of `LANES`.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sums = [0.0f32; LANES];
    for (a, b) in a
        .as_chunks::<LANES>()
        .0
        .iter()
        .zip(b.as_chunks::<LANES>().0)
    {
        for ((sum, a), b) in sums.iter_mut().zip(a).zip(b) {
            *sum += a * b;
        }
    }
    sums.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain_db(taps: &[f64], frequency: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (n, tap) in taps.iter().enumerate() {
            let phase = 2.0 * PI * frequency * n as f64;
            re += tap * phase.cos();
            im += tap * phase.sin();
        }
        20.0 * re.hypot(im).max(1e-12).log10()
    }

    /// The gain of the whole chain at a frequency in hertz.
    fn chain_db(dsd_rate: f64, hz: f64) -> f64 {
        let taps = |input: f64, output: f64| {
            low_pass(PASS * 44_100.0 / input, (output - 44_100.0) / input)
        };
        let mut input = dsd_rate;
        let mut output = input / 8.0;
        let mut total = gain_db(&taps(input, output), hz / input);
        while output > 88_200.0 {
            input = output;
            output /= 2.0;
            total += gain_db(&taps(input, output), hz / input);
        }
        total
    }

    #[test]
    fn the_response_is_flat_and_nothing_aliases() {
        for dsd_rate in [2_822_400.0, 11_289_600.0] {
            for step in 0..=360 {
                let hz = f64::from(step) * 100.0;
                let gain = chain_db(dsd_rate, hz);
                assert!(gain.abs() < 0.1, "{gain:.3} dB at {hz} Hz");
            }
            for step in 0..20_000 {
                let hz = 44_100.0 + f64::from(step) * (dsd_rate / 2.0 - 44_100.0) / 20_000.0;
                let gain = chain_db(dsd_rate, hz);
                assert!(gain < -100.0, "{gain:.1} dB at {hz:.0} Hz");
            }
        }
    }

    #[test]
    fn the_size_of_the_pieces_does_not_change_the_result() {
        let bytes: Vec<u8> = (0..4000u32).map(|i| (i * i / 7) as u8).collect();
        let mut whole = Vec::new();
        Decimator::new(2_822_400).unwrap().push(&bytes, &mut whole);
        assert_eq!(whole.len(), 1000);
        let mut decimator = Decimator::new(2_822_400).unwrap();
        let mut pieces = Vec::new();
        for piece in bytes.chunks(37) {
            decimator.push(piece, &mut pieces);
        }
        assert_eq!(whole, pieces);
    }

    #[test]
    fn full_modulation_is_full_scale() {
        let mut out = Vec::new();
        Decimator::new(2_822_400)
            .unwrap()
            .push(&[0xFF; 4000], &mut out);
        let settled = out.get(900).copied().unwrap();
        assert!((settled - 1.0).abs() < 1e-4, "{settled}");
    }

    #[test]
    fn other_rates_are_refused() {
        for rate in [0, 44_100, 88_200, 1_411_200, 2_822_401, 3 * 2_822_400] {
            assert!(Decimator::new(rate).is_none(), "{rate}");
        }
        assert_eq!(Decimator::new(6_144_000).unwrap().rate(), 96_000);
    }
}
