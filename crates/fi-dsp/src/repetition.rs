//! Whether a sound repeats itself.

use std::ops::Range;
use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

/// Compares a signal with itself at every lag at once.
pub struct Repetition {
    len: usize,
    forward: Arc<dyn RealToComplex<f32>>,
    inverse: Arc<dyn ComplexToReal<f32>>,
}

impl Repetition {
    /// For signals of up to `len` samples.
    pub fn new(len: usize) -> Self {
        let mut planner = RealFftPlanner::new();
        // Twice the length, so that the end does not wrap onto the start.
        Self {
            len,
            forward: planner.plan_fft_forward(2 * len),
            inverse: planner.plan_fft_inverse(2 * len),
        }
    }

    /// How alike the signal and its strongest repetition are, from 0 to 1.
    /// A repetition upside down counts too.
    pub fn strongest(&mut self, signal: &[f32], lags: Range<usize>) -> f32 {
        let mut input = self.forward.make_input_vec();
        let used = signal.get(..self.len).unwrap_or(signal);
        input.iter_mut().zip(used).for_each(|(i, s)| *i = *s);
        let mut bins: Vec<Complex32> = self.forward.make_output_vec();
        // The buffers come from the plans, so their lengths always fit.
        let _ = self.forward.process(&mut input, &mut bins);
        for bin in &mut bins {
            *bin = Complex32::new(bin.norm_sqr(), 0.0);
        }
        let mut products = self.inverse.make_output_vec();
        let _ = self.inverse.process(&mut bins, &mut products);
        let scale = 1.0 / (2 * self.len) as f64;

        // The energy before each sample, for the parts that overlap.
        let mut sum = 0.0f64;
        let mut energy = vec![0.0f64];
        energy.extend(used.iter().map(|v| {
            sum += f64::from(*v) * f64::from(*v);
            sum
        }));
        let before = |n: usize| energy.get(n).copied().unwrap_or(sum);
        lags.take_while(|lag| *lag < used.len())
            .filter_map(|lag| {
                let first = before(used.len() - lag);
                let second = sum - before(lag);
                let product = f64::from(*products.get(lag)?) * scale;
                // Too little is left to compare at this lag.
                let enough = first.min(second) > 1e-3 * sum;
                enough.then(|| (product.abs() / (first * second).sqrt()) as f32)
            })
            .fold(0.0, f32::max)
    }
}
