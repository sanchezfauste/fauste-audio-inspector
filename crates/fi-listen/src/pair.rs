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

    /// Two files. The start of `a` is looked for in `b` around the frame
    /// `at`, up to `margin` before or after. What only one of them has is
    /// heard of neither.
    pub fn of_editions(
        a: &Passage,
        b: &Passage,
        at: usize,
        margin: usize,
    ) -> Result<Self, ListenError> {
        let shared = place(a, b, at, margin)?;
        let mut a = a.part(shared.in_a, shared.frames);
        let mut b = b.part(shared.in_b, shared.frames);
        if a.is_silent() || b.is_silent() {
            return Err(ListenError::Silence);
        }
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

/// The least of the sound of each that has to be in what they share. Where there
/// is almost nothing, any noise resembles any other.
const ENOUGH: f64 = 0.01;

/// What two passages have in common.
struct Shared {
    in_a: usize,
    in_b: usize,
    frames: usize,
}

impl Shared {
    /// With the start of `a` at this frame of `b`, that may be before it.
    fn new(a: usize, b: usize, place: i64) -> Self {
        let in_b = usize::try_from(place).unwrap_or(0);
        let in_a = usize::try_from(-place).unwrap_or(0);
        let frames = a.saturating_sub(in_a).min(b.saturating_sub(in_b));
        Self { in_a, in_b, frames }
    }
}

/// Where the two resemble each other most.
fn place(a: &Passage, b: &Passage, at: usize, margin: usize) -> Result<Shared, ListenError> {
    if a.is_silent() || b.is_silent() {
        return Err(ListenError::Silence);
    }
    let least = a.rate as usize;
    let (at, margin) = (at as i64, margin as i64);
    let alike = correlation(a, b, at - margin, at + margin)?;
    let (up_to_a, up_to_b) = (powers(a), powers(b));
    let within = |up_to: &[f64], from: usize, frames: usize| {
        let sum = |at: usize| up_to.get(at).copied().unwrap_or(0.0);
        sum(from + frames) - sum(from)
    };
    let (all_a, all_b) = (
        within(&up_to_a, 0, a.frames()),
        within(&up_to_b, 0, b.frames()),
    );
    let mut best: Option<(f64, f64, Shared)> = None;
    let mut is_short = true;
    for (place, value) in (at - margin..).zip(&alike) {
        let shared = Shared::new(a.frames(), b.frames(), place);
        if shared.frames < least {
            continue;
        }
        is_short = false;
        let of_a = within(&up_to_a, shared.in_a, shared.frames);
        let of_b = within(&up_to_b, shared.in_b, shared.frames);
        if of_a < ENOUGH * all_a || of_b < ENOUGH * all_b {
            continue;
        }
        // Some editions have the wave upside down.
        let share = value.abs() / (of_a * of_b).sqrt();
        // The more of the passage they share, the better.
        let worth = share * (of_a / all_a).sqrt();
        if best.as_ref().is_none_or(|(most, ..)| worth > *most) {
            best = Some((worth, share, shared));
        }
    }
    match best {
        Some((_, share, shared)) if share >= ALIKE => Ok(shared),
        None if is_short => Err(ListenError::Short),
        _ => Err(ListenError::Different),
    }
}

/// An ear without its offset, which is in every recording of a bad converter
/// and in no sound.
fn centred(ear: &[f32]) -> impl Iterator<Item = f64> {
    let sum: f64 = ear.iter().map(|v| f64::from(*v)).sum();
    let middle = sum / ear.len().max(1) as f64;
    ear.iter().map(move |v| f64::from(*v) - middle)
}

/// The sum of the squares of both ears up to each frame.
fn powers(sound: &Passage) -> Vec<f64> {
    let [left, right] = &sound.ears;
    let squares = centred(left)
        .zip(centred(right))
        .map(|(l, r)| l * l + r * r);
    let mut sum = 0.0;
    let sums = squares.map(|square| {
        sum += square;
        sum
    });
    std::iter::once(0.0).chain(sums).collect()
}

/// The sum of the products of `a` with `b`, with the start of `a` at each frame
/// of `b` from `first` to `last`. Each ear with its own: added before, one could
/// take the other away.
fn correlation(a: &Passage, b: &Passage, first: i64, last: i64) -> Result<Vec<f64>, ListenError> {
    let failed = |error: realfft::FftError| ListenError::Encoder(error.to_string());
    // The sum goes round: with this much room, what comes back from the other
    // end does not reach these places.
    let size = (b.frames() + first.unsigned_abs() as usize)
        .max(a.frames() + last.unsigned_abs() as usize)
        + 1;
    let size = size.next_power_of_two();
    let mut planner = RealFftPlanner::<f64>::new();
    let (there, back) = (
        planner.plan_fft_forward(size),
        planner.plan_fft_inverse(size),
    );
    let spectrum = |ear: &[f32]| {
        let mut padded: Vec<f64> = centred(ear).collect();
        padded.resize(size, 0.0);
        let mut out = there.make_output_vec();
        there.process(&mut padded, &mut out).map_err(failed)?;
        Ok::<_, ListenError>(out)
    };
    let mut both = there.make_output_vec();
    for (a, b) in a.ears.iter().zip(&b.ears) {
        for ((sum, a), b) in both.iter_mut().zip(spectrum(a)?).zip(spectrum(b)?) {
            *sum += b * a.conj();
        }
    }
    let mut out = back.make_output_vec();
    back.process(&mut both, &mut out).map_err(failed)?;
    let at = |place: i64| usize::try_from(place.rem_euclid(size as i64)).unwrap_or(0);
    let values = (first..=last).map(|place| out.get(at(place)).copied().unwrap_or(0.0));
    Ok(values.map(|value| value / size as f64).collect())
}
