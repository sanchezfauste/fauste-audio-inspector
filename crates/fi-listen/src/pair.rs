//! Two passages that differ only in their sound.

use realfft::RealFftPlanner;

use crate::{ListenError, Passage, Side};

/// Two sounds of the same rate and length.
#[derive(Debug, Clone)]
pub struct Pair {
    a: Passage,
    b: Passage,
}

impl Pair {
    /// A sound and what was made from it: already in time, and with the level
    /// that it has.
    pub fn of_copy(a: Passage, b: Passage) -> Self {
        Self { a, b }
    }

    /// Two files. `b` has `margin` frames more than `a` at each side, to be
    /// moved within them.
    pub fn of_editions(mut a: Passage, b: &Passage, margin: usize) -> Result<Self, ListenError> {
        let from = place(&a, b, 2 * margin)?;
        let frames = a.frames();
        let ears = b.ears.each_ref().map(|ear| {
            let part = ear.iter().skip(from).take(frames);
            part.copied().collect::<Vec<f32>>()
        });
        let mut b = Passage { rate: b.rate, ears };
        let (of_a, of_b) = (a.power(), b.power());
        if of_a > of_b {
            a.scale((of_b / of_a).sqrt() as f32);
        } else {
            b.scale((of_a / of_b).sqrt() as f32);
        }
        Ok(Self { a, b })
    }

    /// Ready for a device: at its rate, and neither over full scale.
    pub fn at_rate(self, rate: u32) -> Result<Self, ListenError> {
        let mut a = self.a.at_rate(rate)?;
        let mut b = self.b.at_rate(rate)?;
        let peak = a.peak().max(b.peak());
        if peak > 1.0 {
            // A hair more, for the rounding.
            let gain = 0.999 / peak;
            a.scale(gain);
            b.scale(gain);
        }
        Ok(Self { a, b })
    }

    pub fn rate(&self) -> u32 {
        self.a.rate
    }

    pub fn side(&self, side: Side) -> &Passage {
        match side {
            Side::A => &self.a,
            Side::B => &self.b,
        }
    }
}

/// How alike the same recording has to be, from 0 to 1.
const ALIKE: f64 = 0.5;

/// Under this mean power (-90 dBFS) there is nothing to compare.
const SILENCE: f64 = 1e-9;

/// The place in `b`, of the first `places`, that resembles `a` most.
fn place(a: &Passage, b: &Passage, places: usize) -> Result<usize, ListenError> {
    if a.power() < SILENCE || b.power() < SILENCE {
        return Err(ListenError::Silence);
    }
    let mono = |sound: &Passage| -> Vec<f32> {
        let [left, right] = &sound.ears;
        left.iter().zip(right).map(|(l, r)| l + r).collect()
    };
    let (a, b) = (mono(a), mono(b));
    let alike = correlation(&a, &b, places)?;
    // The power of `b` under `a`, that changes as it moves.
    let square = |v: &f32| f64::from(*v).powi(2);
    let of_a: f64 = a.iter().map(square).sum();
    let mut under: f64 = b.iter().take(a.len()).map(square).sum();
    let (mut best, mut most) = (0, 0.0);
    let ahead = b.iter().skip(a.len()).chain(std::iter::repeat(&0.0));
    for (place, ((value, leaves), enters)) in alike.iter().zip(&b).zip(ahead).enumerate() {
        // Some editions have the wave upside down.
        let share = f64::from(value.abs()) / (of_a * under).sqrt().max(f64::MIN_POSITIVE);
        if share > most {
            (best, most) = (place, share);
        }
        under = (under + square(enters) - square(leaves)).max(0.0);
    }
    // Where there is almost nothing, any noise resembles any other.
    if most < ALIKE {
        return Err(ListenError::Different);
    }
    Ok(best)
}

/// The sum of the products of `a` with `b`, from each of the first places.
fn correlation(a: &[f32], b: &[f32], places: usize) -> Result<Vec<f32>, ListenError> {
    let failed = |error: realfft::FftError| ListenError::Encoder(error.to_string());
    let size = (a.len() + b.len()).next_power_of_two();
    let mut planner = RealFftPlanner::<f32>::new();
    let (there, back) = (
        planner.plan_fft_forward(size),
        planner.plan_fft_inverse(size),
    );
    let spectrum = |sound: &[f32]| {
        let mut padded = sound.to_vec();
        padded.resize(size, 0.0);
        let mut out = there.make_output_vec();
        there.process(&mut padded, &mut out).map_err(failed)?;
        Ok::<_, ListenError>(out)
    };
    let (of_a, mut both) = (spectrum(a)?, spectrum(b)?);
    for (b, a) in both.iter_mut().zip(&of_a) {
        *b *= a.conj();
    }
    let mut out = back.make_output_vec();
    back.process(&mut both, &mut out).map_err(failed)?;
    out.truncate(places + 1);
    out.iter_mut().for_each(|v| *v /= size as f32);
    Ok(out)
}
