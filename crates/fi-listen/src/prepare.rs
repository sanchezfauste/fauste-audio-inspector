//! From what the person chose to two sounds that wait to be heard.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use fi_decode::Decoder;

use crate::{ListenError, Pair, Passage, Playing, Sink, can_simulate, simulate};

/// How long a passage is, when the track gives for it.
pub const SECONDS: f64 = 20.0;

/// How far apart two editions may be, in seconds.
const APART: f64 = 2.0;

/// What a track is compared with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum With {
    /// Itself after an MP3 of so many kbps.
    Mp3(u32),
    File(PathBuf),
}

/// What the person chose.
#[derive(Debug, Clone)]
pub struct Plan {
    pub track: PathBuf,
    /// In seconds.
    pub start: f64,
    pub seconds: f64,
    pub with: With,
}

/// Two sounds that wait to be heard.
pub struct Ready {
    pub playing: Playing,
    /// The rate that both were converted to, if they were.
    pub converted: Option<u32>,
}

/// Prepares the two sounds; `None` if it was cancelled. It takes a moment.
pub fn prepare(
    plan: &Plan,
    sink: &dyn Sink,
    volume: f32,
    cancel: &AtomicBool,
) -> Result<Option<Ready>, ListenError> {
    if plan.seconds < 1.0 {
        return Err(ListenError::Short);
    }
    let read = |path: &Path, start: f64, seconds: f64| {
        let rate = f64::from(Decoder::open(path)?.info().sample_rate);
        let frames = (seconds * rate).round() as usize;
        Passage::read(path, (start * rate).round() as i64, frames, cancel)
    };
    let Some(a) = read(&plan.track, plan.start, plan.seconds)? else {
        return Ok(None);
    };
    let rate = a.rate;
    if a.frames() < rate as usize {
        // The file is not the one that was analysed.
        return Err(ListenError::Short);
    }
    let (pair, other_rate) = match &plan.with {
        With::Mp3(_) if !can_simulate(rate) => return Err(ListenError::Rate),
        With::Mp3(_) if a.is_silent() => return Err(ListenError::Silence),
        With::Mp3(kbps) => {
            let b = simulate(&a, *kbps)?;
            (Pair::of_copy(a, b), rate)
        }
        With::File(path) => {
            let Some(b) = read(path, plan.start - APART, plan.seconds + 2.0 * APART)? else {
                return Ok(None);
            };
            let frames = |seconds: f64| (seconds * f64::from(rate)).round() as usize;
            let other_rate = b.rate;
            let b = b.at_rate(rate)?;
            // It cannot begin before its track does.
            let before = APART.min(plan.start);
            (
                Pair::of_editions(&a, &b, frames(before), frames(APART))?,
                other_rate,
            )
        }
    };
    let device = sink.rate(rate)?;
    let pair = pair.at_rate(device)?;
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    Ok(Some(Ready {
        playing: sink.start(pair, volume)?,
        converted: (device != rate || other_rate != rate).then_some(device),
    }))
}
