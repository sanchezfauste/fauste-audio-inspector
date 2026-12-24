//! D6 to D9: damage in the sound itself.

use fi_decode::Samples;
use fi_model::{Damage, FrameRange, Marks};

use crate::thresholds::{
    CLICK_CLEARANCE, CLICK_MIN, CLICK_REACH, CUT_END, CUT_FADE, CUT_START, DROPOUT_MAX_MS,
    DROPOUT_MIN_MS, DROPOUT_SOUND, MARKS_KEPT, STUCK_MAX_FLAT, STUCK_MAX_PEAK, STUCK_MIN_FRAMES,
    STUCK_MIN_MOTION,
};

/// Looks along a whole track, holding about two seconds of it.
pub struct DamageDetector {
    rate: usize,
    /// The part being looked at. Its first frame is `start`.
    channels: Vec<Vec<f32>>,
    start: u64,
    /// The frames of it that were looked at already.
    seen: usize,
    dropouts: Marks,
    clicks: Vec<FrameRange>,
    /// D7 depends on the peak of the channel, known only at the end.
    stuck: Vec<Stuck>,
    peaks: Vec<f32>,
    starts_with_sound: Option<bool>,
}

struct Stuck {
    channel: usize,
    level: f32,
    range: FrameRange,
}

/// The candidates of D7 and D8 kept until the end. Only a track full of them
/// has more.
const CANDIDATES: usize = 4096;

impl DamageDetector {
    pub fn new(rate: u32, channels: usize) -> Self {
        Self {
            rate: rate as usize,
            channels: vec![Vec::new(); channels],
            start: 0,
            seen: 0,
            dropouts: Marks::default(),
            clicks: Vec::new(),
            stuck: Vec::new(),
            peaks: vec![0.0; channels],
            starts_with_sound: None,
        }
    }

    /// Adds a block that starts at a frame.
    pub fn add(&mut self, start: u64, samples: &Samples) {
        match samples {
            Samples::Int(block) => {
                self.gather(start, block, |v| (f64::from(*v) / 2f64.powi(31)) as f32)
            }
            // Invalid samples are a fault, reported apart. No comparison is true
            // of them, so nothing is found there.
            Samples::Float(block) => {
                self.gather(start, block, |v| if v.is_finite() { *v } else { f32::NAN });
            }
        }
    }

    fn gather<T>(&mut self, start: u64, block: &[Vec<T>], convert: impl Fn(&T) -> f32) {
        let held = self.held();
        if start != self.start + held as u64 {
            // Audio is missing in between, which is reported apart.
            self.look(held);
            self.channels.iter_mut().for_each(Vec::clear);
            (self.start, self.seen) = (start, 0);
        }
        let frames = block.first().map_or(0, Vec::len);
        let full = (2 * self.rate).max(2 * self.ahead());
        let mut at = 0;
        while at < frames {
            let take = full.saturating_sub(self.held()).clamp(1, frames - at);
            for (channel, block) in self.channels.iter_mut().zip(block) {
                let new = block.get(at..at + take).unwrap_or_default();
                channel.extend(new.iter().map(&convert));
            }
            at += take;
            if self.held() >= full {
                self.look(self.held() - self.ahead());
                let done = self.seen.saturating_sub(self.around());
                for channel in &mut self.channels {
                    channel.drain(..done.min(channel.len()));
                }
                self.start += done as u64;
                self.seen -= done;
            }
        }
    }

    pub fn finish(mut self) -> Damage {
        let held = self.held();
        self.look(held);
        let moment = self.moment();
        let level = |from: usize, to: usize| {
            let of = |c: &Vec<f32>| rms(c.get(from..to).unwrap_or_default());
            self.channels.iter().map(of).fold(0.0, f32::max)
        };
        let end = level(held.saturating_sub(moment), held);
        let before = level(
            held.saturating_sub(11 * moment),
            held.saturating_sub(moment),
        );
        let mut stuck = Marks::default();
        let mut last = 0;
        self.stuck.sort_by_key(|stuck| stuck.range.start);
        for found in &self.stuck {
            let peak = self.peaks.get(found.channel).copied().unwrap_or(0.0);
            // Both channels at once are one place.
            if found.level < peak * STUCK_MAX_PEAK && found.range.start >= last {
                last = found.range.end;
                mark(&mut stuck, found.range);
            }
        }
        self.clicks.sort_by_key(|range| range.start);
        let mut clicks = Marks::default();
        let mut last = None;
        for range in &self.clicks {
            // The same moment in another channel is one click.
            if last.is_none_or(|last| range.start > last + 2) {
                mark(&mut clicks, *range);
            }
            last = Some(range.start);
        }
        Damage {
            dropouts: self.dropouts,
            stuck,
            clicks,
            starts_with_sound: self.starts_with_sound.unwrap_or(false),
            ends_with_sound: held >= 11 * moment && end > CUT_END && end > before * CUT_FADE,
        }
    }

    fn held(&self) -> usize {
        self.channels.first().map_or(0, Vec::len)
    }

    /// 10 ms.
    fn moment(&self) -> usize {
        self.rate / 100
    }

    /// The frames before and after a place that are looked at to judge it.
    fn around(&self) -> usize {
        (self.rate / 200).max(CLICK_REACH + 4)
    }

    /// The most that one place and what follows it can take.
    fn ahead(&self) -> usize {
        self.rate * DROPOUT_MAX_MS / 1000 + 2 * self.around()
    }

    /// Looks at what starts before a frame.
    fn look(&mut self, to: usize) {
        if self.starts_with_sound.is_none() && self.held() > 0 {
            let moment = self.moment().min(self.held());
            let first = self.channels.iter().filter_map(|c| c.get(..moment));
            self.starts_with_sound = Some(first.map(rms).fold(0.0, f32::max) > CUT_START);
        }
        let channels = std::mem::take(&mut self.channels);
        let from = self.seen;
        self.look_for_dropouts(&channels, from, to);
        for (n, channel) in channels.iter().enumerate() {
            let new = channel.get(from..to).unwrap_or_default();
            let peak = new.iter().fold(0.0f32, |max, v| max.max(v.abs()));
            if let Some(all) = self.peaks.get_mut(n) {
                *all = all.max(peak);
            }
            self.look_for_stuck(n, channel, from, to);
            self.look_for_clicks(channel, from, to);
        }
        self.channels = channels;
        self.seen = self.seen.max(to);
    }

    fn range(&self, from: usize, to: usize) -> FrameRange {
        FrameRange {
            start: self.start + from as u64,
            end: self.start + to as u64,
        }
    }

    fn look_for_dropouts(&mut self, channels: &[Vec<f32>], from: usize, to: usize) {
        let around = self.rate / 200;
        let [shortest, longest] = [DROPOUT_MIN_MS, DROPOUT_MAX_MS].map(|ms| self.rate * ms / 1000);
        let is_zero = |n: usize| channels.iter().all(|c| c.get(n) == Some(&0.0));
        let goes_on = |n: usize| is_zero(n) && n.checked_sub(1).is_some_and(is_zero);
        for (start, run) in runs(from, to, goes_on) {
            let end = start + run;
            if !(shortest..=longest).contains(&(end - start)) {
                continue;
            }
            let has_sound = |from: Option<usize>, to: usize| {
                let of = |c: &Vec<f32>| Some(rms(c.get(from?..to)?));
                channels
                    .iter()
                    .filter_map(of)
                    .any(|level| level > DROPOUT_SOUND)
            };
            if has_sound(start.checked_sub(around), start) && has_sound(Some(end), end + around) {
                let range = self.range(start, end);
                mark(&mut self.dropouts, range);
            }
        }
    }

    fn look_for_stuck(&mut self, n: usize, channel: &[f32], from: usize, to: usize) {
        let around = self.rate / 200;
        let goes_on = |n: usize| {
            let pair = n.checked_sub(1).and_then(|before| channel.get(before..=n));
            matches!(pair, Some([a, b]) if a == b && *a != 0.0)
        };
        for (at, run) in runs(from, to, goes_on) {
            let long = STUCK_MIN_FRAMES.max(self.rate * STUCK_MIN_FRAMES / 44_100);
            if run < long || self.stuck.len() >= CANDIDATES {
                continue;
            }
            let end = at + run;
            let before = at
                .checked_sub(around)
                .and_then(|from| channel.get(from..at));
            let after = channel.get(end..end + around);
            let moves = |side: Option<&[f32]>| {
                side.is_some_and(|v| motion(v) > STUCK_MIN_MOTION && flat(v) < STUCK_MAX_FLAT)
            };
            if moves(before) && moves(after) {
                self.stuck.push(Stuck {
                    channel: n,
                    level: channel.get(at).copied().unwrap_or(0.0).abs(),
                    range: self.range(at, end),
                });
            }
        }
    }

    fn look_for_clicks(&mut self, channel: &[f32], from: usize, to: usize) {
        // How far a sample is from the cubic through the two on each side.
        let error = |n: usize| match channel.get(n.checked_sub(2)?..n + 3)? {
            [a, b, x, c, d] => Some(x - (4.0 * (b + c) - a - d) / 6.0),
            _ => None,
        };
        for at in from.max(CLICK_REACH + 2)..to {
            let Some(found) = error(at).filter(|error| error.abs() > CLICK_MIN) else {
                continue;
            };
            let is_near = |n, wanted: f32| {
                let clearance = found.abs() / CLICK_CLEARANCE;
                error(n).is_some_and(|error| (error - wanted * found).abs() < clearance)
            };
            // One sample out of place puts those beside it out too, by these
            // parts of it. A step or a drum leaves another pattern.
            let is_like = |d: usize, wanted| is_near(at - d, wanted) && is_near(at + d, wanted);
            if is_like(1, -2.0 / 3.0)
                && is_like(2, 1.0 / 6.0)
                && (3..=CLICK_REACH).all(|d| is_like(d, 0.0))
                && self.clicks.len() < CANDIDATES
            {
                self.clicks.push(self.range(at, at + 1));
            }
        }
    }
}

/// Counts a place, and keeps it if it is among the first.
fn mark(marks: &mut Marks, range: FrameRange) {
    marks.total = marks.total.saturating_add(1);
    if marks.ranges.len() < MARKS_KEPT {
        marks.ranges.push(range);
    }
}

/// Where samples that are alike begin, from one frame up to another, and how
/// many there are. `goes_on` says if one is like the one before, and is false
/// past the end. A run that comes from before does not count again.
fn runs(from: usize, to: usize, goes_on: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut start = from;
    while start < to {
        let mut end = start + 1;
        while goes_on(end) {
            end += 1;
        }
        if end - start > 1 && !goes_on(start) {
            found.push((start, end - start));
        }
        start = end;
    }
    found
}

fn rms(samples: &[f32]) -> f32 {
    let sum: f32 = samples.iter().map(|v| v * v).sum();
    (sum / samples.len().max(1) as f32).sqrt()
}

/// How far each sample is from the one before, on average.
fn motion(samples: &[f32]) -> f32 {
    let steps = samples.iter().zip(samples.iter().skip(1));
    let sum: f32 = steps.map(|(a, b)| (a - b).abs()).sum();
    sum / samples.len().max(1) as f32
}

/// The fraction of samples that are the same as the one before.
fn flat(samples: &[f32]) -> f32 {
    let pairs = samples.iter().zip(samples.iter().skip(1));
    pairs.filter(|(a, b)| a == b).count() as f32 / samples.len().max(1) as f32
}
