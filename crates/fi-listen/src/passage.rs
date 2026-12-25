//! Some seconds of a track.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_decode::{Decoder, Samples};
use rubato::audioadapter_buffers::direct::SequentialSliceOfVecs;
use rubato::{Fft, FixedSync, Resampler};

use crate::ListenError;

/// No sound has a higher rate, and memory is taken by what a file declares.
const HIGHEST_RATE: u32 = 768_000;
/// 40 dB over full scale. Floating point can go over it, but not so far.
const LOUDEST: f32 = 100.0;

/// Sound for two ears, with full scale at 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Passage {
    pub rate: u32,
    /// Left and right, of the same length.
    pub ears: [Vec<f32>; 2],
}

impl Passage {
    /// Reads `frames` from `start`, both at the rate of the file. What falls
    /// out of the track is left out, so that it may be shorter: silence in its
    /// place would tell it from another. `None` if it was cancelled.
    pub fn read(
        path: &Path,
        start: i64,
        frames: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<Self>, ListenError> {
        let mut decoder = Decoder::open(path)?;
        let rate = decoder.info().sample_rate;
        if !(1..=2).contains(&decoder.info().channels) {
            return Err(ListenError::Channels);
        }
        if rate > HIGHEST_RATE {
            return Err(ListenError::Strange);
        }
        // Before the track there is nothing.
        let before = usize::try_from(start.saturating_neg()).unwrap_or(0);
        let (start, frames) = (start.max(0), frames.saturating_sub(before));
        let mut ears = [Vec::new(), Vec::new()];
        while let Some(block) = decoder.next_block() {
            if cancel.load(Ordering::Relaxed) {
                return Ok(None);
            }
            // Where the block begins in the passage; before it, if negative.
            let place = i64::try_from(block.start).unwrap_or(i64::MAX);
            let place = place.saturating_sub(start);
            if place >= i64::try_from(frames).unwrap_or(i64::MAX) {
                break;
            }
            match block.samples {
                Samples::Int(channels) => copy(&mut ears, frames, channels, place, |v| {
                    (f64::from(*v) / 2f64.powi(31)) as f32
                }),
                Samples::Float(channels) => copy(&mut ears, frames, channels, place, |v| {
                    if v.is_finite() { *v } else { 0.0 }
                }),
            }
        }
        let read = Self { rate, ears };
        if read.peak() > LOUDEST {
            return Err(ListenError::Strange);
        }
        Ok(Some(read))
    }

    pub fn frames(&self) -> usize {
        self.ears[0].len()
    }

    /// The mean power of both ears.
    pub(crate) fn power(&self) -> f64 {
        let sum: f64 = self.values().map(|v| f64::from(v).powi(2)).sum();
        sum / (2 * self.frames().max(1)) as f64
    }

    /// A stretch of it.
    pub(crate) fn part(&self, from: usize, frames: usize) -> Self {
        let ears = self.ears.each_ref().map(|ear| {
            let part = ear.iter().skip(from).take(frames);
            part.copied().collect()
        });
        Self {
            rate: self.rate,
            ears,
        }
    }

    /// Under -90 dBFS there is nothing to compare.
    pub(crate) fn is_silent(&self) -> bool {
        self.power() < 1e-9
    }

    pub(crate) fn peak(&self) -> f32 {
        self.values().fold(0.0, |peak, v| peak.max(v.abs()))
    }

    pub(crate) fn scale(&mut self, gain: f32) {
        for ear in &mut self.ears {
            ear.iter_mut().for_each(|v| *v *= gain);
        }
    }

    fn values(&self) -> impl Iterator<Item = f32> {
        self.ears.iter().flatten().copied()
    }

    /// Cut, or with silence at its end, to have this length.
    pub(crate) fn of_length(mut self, frames: usize) -> Self {
        for ear in &mut self.ears {
            ear.resize(frames, 0.0);
        }
        self
    }

    /// The same sound at another rate.
    pub(crate) fn at_rate(self, rate: u32) -> Result<Self, ListenError> {
        if rate == self.rate {
            return Ok(self);
        }
        let failed = |error: &dyn std::fmt::Display| ListenError::Device(error.to_string());
        let (from, to) = (self.rate as usize, rate as usize);
        let mut fft =
            Fft::<f32>::new(from, to, 4096, 2, FixedSync::Both).map_err(|e| failed(&e))?;
        let frames = self.frames();
        let input = SequentialSliceOfVecs::new(&self.ears, 2, frames).map_err(|e| failed(&e))?;
        let whole = fft
            .process_all(&input, frames, None)
            .map_err(|e| failed(&e))?;
        let mut ears = [Vec::new(), Vec::new()];
        for frame in whole.take_data().as_chunks::<2>().0 {
            for (ear, value) in ears.iter_mut().zip(frame) {
                ear.push(*value);
            }
        }
        Ok(Self { rate, ears })
    }
}

/// Puts a block in its place, up to `frames`. One channel goes to both ears.
fn copy<T>(
    ears: &mut [Vec<f32>; 2],
    frames: usize,
    channels: &[Vec<T>],
    place: i64,
    value: impl Fn(&T) -> f32,
) {
    let skip = usize::try_from(place.saturating_neg()).unwrap_or(0);
    let place = usize::try_from(place).unwrap_or(0);
    let last = channels.len().saturating_sub(1);
    for (index, ear) in ears.iter_mut().enumerate() {
        let from = channels.get(index.min(last)).into_iter().flatten();
        // What the decoder could not read stays silent, in its place.
        ear.resize(place, 0.0);
        ear.extend(from.skip(skip).take(frames - place.min(frames)).map(&value));
    }
}
