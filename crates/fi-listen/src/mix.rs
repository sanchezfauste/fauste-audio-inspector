//! What the device asks for, sample by sample.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::{Pair, Side};

/// What the person wants to hear, for the thread of the device to read
/// without waiting.
#[derive(Debug, Default)]
pub struct Control {
    /// Counts what was asked, and says what in its two lowest bits.
    asked: AtomicU64,
    volume: AtomicU32,
    /// Where it is, from 0 to 1.
    share: AtomicU32,
    lost: AtomicBool,
}

const STOP: u64 = 0;

impl Control {
    pub fn new(volume: f32) -> Self {
        let control = Self::default();
        control.set_volume(volume);
        control
    }

    fn ask(&self, what: u64) {
        let count = self.asked.load(Ordering::Relaxed) >> 2;
        self.asked.store((count + 1) << 2 | what, Ordering::Relaxed);
    }

    /// Goes to one of the two at the same point; from the start after a stop.
    pub fn play(&self, side: Side) {
        self.ask(match side {
            Side::A => 1,
            Side::B => 2,
        });
    }

    pub fn stop(&self) {
        self.ask(STOP);
    }

    pub fn is_playing(&self) -> bool {
        self.asked.load(Ordering::Relaxed) & 3 != STOP
    }

    /// From 0 to 1.
    pub fn set_volume(&self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0).to_bits();
        self.volume.store(volume, Ordering::Relaxed);
    }

    fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }

    pub fn share(&self) -> f32 {
        f32::from_bits(self.share.load(Ordering::Relaxed))
    }

    /// Whether the device stopped answering.
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    pub(crate) fn lose(&self) {
        self.lost.store(true, Ordering::Relaxed);
    }
}

/// How long the sound takes to come and to go, in seconds.
const FADE: f32 = 0.005;
/// How long nothing sounds in a change.
const GAP: f32 = 0.010;

/// The two sounds, mixed for a device.
pub struct Mix {
    pair: Arc<Pair>,
    control: Arc<Control>,
    /// The last thing that was asked.
    seen: u64,
    sounding: Option<Side>,
    /// It fades, to do what was asked.
    leaving: bool,
    /// Frames of silence left.
    gap: u32,
    level: f32,
    volume: f32,
    at: usize,
}

impl Mix {
    pub fn new(pair: Arc<Pair>, control: Arc<Control>) -> Self {
        Self {
            pair,
            volume: control.volume(),
            control,
            seen: 0,
            sounding: None,
            leaving: false,
            gap: 0,
            level: 0.0,
            at: 0,
        }
    }

    /// The next frame, left and right.
    pub fn next_frame(&mut self) -> [f32; 2] {
        let rate = self.pair.rate() as f32;
        let step = 1.0 / (FADE * rate);
        let asked = self.control.asked.load(Ordering::Relaxed);
        if asked != self.seen {
            self.seen = asked;
            self.leaving = true;
        }
        if self.leaving {
            self.level = (self.level - step).max(0.0);
            if self.level == 0.0 {
                self.leaving = false;
                self.gap = (GAP * rate) as u32;
                self.sounding = match asked & 3 {
                    1 => Some(Side::A),
                    2 => Some(Side::B),
                    _ => None,
                };
                if self.sounding.is_none() {
                    self.at = 0;
                }
            }
        } else if self.gap > 0 {
            self.gap -= 1;
        } else {
            self.level = (self.level + step).min(1.0);
        }
        self.volume += (self.control.volume() - self.volume) * 0.002;
        let Some(side) = self.sounding else {
            return [0.0; 2];
        };
        let sound = self.pair.side(side);
        let frames = sound.frames().max(1);
        // The passage comes and goes at its ends too, where it starts again.
        let edge = self.at.min(frames - 1 - self.at.min(frames - 1));
        let gain = self.level * self.volume * (edge as f32 * step).min(1.0);
        let frame = [0, 1].map(|ear: usize| {
            let ear = sound.ears.get(ear);
            ear.and_then(|ear| ear.get(self.at)).copied().unwrap_or(0.0) * gain
        });
        self.at = (self.at + 1) % frames;
        let share = self.at as f32 / frames as f32;
        self.control.share.store(share.to_bits(), Ordering::Relaxed);
        frame
    }
}
