//! Power spectra.

use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{RealFftPlanner, RealToComplex};

use crate::hann;

/// The power of frames of a fixed length, through a Hann window.
pub struct PowerSpectrum {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    input: Vec<f32>,
    output: Vec<Complex32>,
    scratch: Vec<Complex32>,
}

impl PowerSpectrum {
    pub fn new(len: usize) -> Self {
        let fft = RealFftPlanner::new().plan_fft_forward(len);
        // A full-scale sine at the centre of a bin has a power of 1.
        let scale = 4.0 / len as f32;
        Self {
            window: hann(len).iter().map(|w| w * scale).collect(),
            input: fft.make_input_vec(),
            output: fft.make_output_vec(),
            scratch: fft.make_scratch_vec(),
            fft,
        }
    }

    pub fn bins(&self) -> usize {
        self.output.len()
    }

    /// Adds the power of one frame to `sum`. A frame shorter than the
    /// window is taken as followed by silence.
    pub fn add(&mut self, frame: &[f32], sum: &mut [f32]) {
        let samples = frame.iter().chain(std::iter::repeat(&0.0));
        for ((i, s), w) in self.input.iter_mut().zip(samples).zip(&self.window) {
            *i = s * w;
        }
        // The buffers come from the plan, so their lengths always fit.
        let done =
            self.fft
                .process_with_scratch(&mut self.input, &mut self.output, &mut self.scratch);
        if done.is_ok() {
            for (s, v) in sum.iter_mut().zip(&self.output) {
                *s += v.norm_sqr();
            }
        }
    }
}
