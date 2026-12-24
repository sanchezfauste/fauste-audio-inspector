//! The modified discrete cosine transform.

use std::f64::consts::PI;
use std::sync::Arc;

use realfft::num_complex::{Complex32, Complex64};
use rustfft::{Fft, FftPlanner};

/// An MDCT of `N` lines over windows of `2N` samples, scaled so that white
/// noise of unit variance gives lines of unit variance.
pub struct Mdct {
    window: Vec<f32>,
    fft: Arc<dyn Fft<f32>>,
    twiddles: Vec<Complex32>,
    windowed: Vec<f32>,
    folded: Vec<f32>,
    buffer: Vec<Complex32>,
    scratch: Vec<Complex32>,
    scale: f32,
}

impl Mdct {
    /// `window` has twice as many samples as the transform has lines, which
    /// must be a multiple of 4.
    pub fn new(window: &[f32]) -> Self {
        let lines = window.len() / 2;
        let fft = FftPlanner::new().plan_fft_forward(lines / 2);
        let twiddle = |k| {
            let angle = -PI * (8 * k + 1) as f64 / (8 * lines) as f64;
            let v = Complex64::from_polar(1.0, angle);
            Complex32::new(v.re as f32, v.im as f32)
        };
        Self {
            window: window.to_vec(),
            twiddles: (0..lines / 2).map(twiddle).collect(),
            windowed: vec![0.0; 2 * lines],
            folded: vec![0.0; lines],
            buffer: vec![Complex32::default(); lines / 2],
            scratch: vec![Complex32::default(); fft.get_inplace_scratch_len()],
            scale: (2.0 / lines as f32).sqrt(),
            fft,
        }
    }

    /// Transforms `2N` samples into `N` lines. Does nothing when a slice is
    /// too short.
    pub fn transform(&mut self, input: &[f32], out: &mut [f32]) {
        let lines = self.folded.len();
        if input.len() < 2 * lines || out.len() < lines {
            return;
        }
        // The window's halves fold onto each other: with quarters a, b, c, d
        // the input of the DCT-IV is (-c reversed - d, a - b reversed).
        let half = lines / 2;
        let products = input.iter().zip(&self.window).map(|(s, w)| s * w);
        self.windowed
            .iter_mut()
            .zip(products)
            .for_each(|(o, p)| *o = p);
        let (ab, cd) = self.windowed.split_at(lines);
        let ((a, b), (c, d)) = (ab.split_at(half), cd.split_at(half));
        let (first, second) = self.folded.split_at_mut(half);
        for ((f, c), d) in first.iter_mut().zip(c.iter().rev()).zip(d) {
            *f = -c - d;
        }
        for ((s, a), b) in second.iter_mut().zip(a).zip(b.iter().rev()) {
            *s = a - b;
        }
        // A DCT-IV through a complex FFT of half its length.
        let even = self.folded.iter().step_by(2);
        let odd = self.folded.iter().rev().step_by(2);
        for (((b, re), im), t) in self
            .buffer
            .iter_mut()
            .zip(even)
            .zip(odd)
            .zip(&self.twiddles)
        {
            *b = Complex32::new(*re, *im) * t;
        }
        self.fft
            .process_with_scratch(&mut self.buffer, &mut self.scratch);
        let Some(out) = out.get_mut(..lines) else {
            return;
        };
        // Even lines come out in order, and odd ones from the end.
        for ((pair, b), t) in out
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(&self.buffer)
            .zip(&self.twiddles)
        {
            pair[0] = (b * t).re * self.scale;
        }
        for ((pair, b), t) in out
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .rev()
            .zip(&self.buffer)
            .zip(&self.twiddles)
        {
            pair[1] = -(b * t).im * self.scale;
        }
    }
}
