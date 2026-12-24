//! Which part of a spectrogram is on show.

use fi_model::FrameRange;

/// No closer than one transform.
const MIN_FRAMES: f64 = 1024.0;
/// No closer than this share of the frequencies.
const MIN_HZ_SHARE: f64 = 1.0 / 64.0;

/// A stretch of time and of frequency, inside those of the track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    time: Span,
    hz: Span,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Span {
    low: f64,
    high: f64,
    /// The highest there is; the lowest is 0.
    end: f64,
    /// The shortest span.
    least: f64,
}

impl Span {
    fn new(end: f64, least: f64) -> Self {
        Self {
            low: 0.0,
            high: end,
            end,
            least: least.min(end),
        }
    }

    fn at(&self, share: f64) -> f64 {
        self.low + share * (self.high - self.low)
    }

    fn zoom(&mut self, factor: f64, at: f64) {
        let fixed = self.at(at);
        let length = ((self.high - self.low) * factor).clamp(self.least, self.end);
        self.place(fixed - at * length, length);
    }

    /// Puts a span of this length as near to `low` as the track allows.
    fn place(&mut self, low: f64, length: f64) {
        self.low = low.clamp(0.0, self.end - length);
        self.high = self.low + length;
    }

    fn pan(&mut self, share: f64) {
        let length = self.high - self.low;
        self.place(self.low + share * length, length);
    }
}

impl View {
    /// All of a track.
    pub fn new(track: FrameRange, sample_rate: u32) -> Self {
        let highest = f64::from(sample_rate) / 2.0;
        Self {
            time: Span::new(track.end as f64, MIN_FRAMES),
            hz: Span::new(highest, highest * MIN_HZ_SHARE),
        }
    }

    pub fn range(&self) -> FrameRange {
        FrameRange {
            start: self.time.low.round() as u64,
            end: self.time.high.round() as u64,
        }
    }

    /// The position, in frames, at a share of the width.
    pub fn frame_at(&self, share: f64) -> f64 {
        self.time.at(share)
    }

    /// The frequency at a share of the height, from the bottom.
    pub fn hz_at(&self, share: f64) -> f64 {
        self.hz.at(share)
    }

    /// Where a position falls, as a share of the width.
    pub fn share_of_frame(&self, frame: f64) -> f64 {
        (frame - self.time.low) / (self.time.high - self.time.low).max(1.0)
    }

    /// Where a frequency falls, as a share of the height.
    pub fn share_of_hz(&self, hz: f64) -> f64 {
        (hz - self.hz.low) / (self.hz.high - self.hz.low).max(1.0)
    }

    /// Shows `factor` times as much time, around a share of the width.
    pub fn zoom_time(&mut self, factor: f64, at: f64) {
        self.time.zoom(factor, at);
    }

    pub fn zoom_hz(&mut self, factor: f64, at: f64) {
        self.hz.zoom(factor, at);
    }

    /// Moves by shares of what is on show.
    pub fn pan(&mut self, time: f64, hz: f64) {
        self.time.pan(time);
        self.hz.pan(hz);
    }

    pub fn reset(&mut self) {
        (self.time.low, self.time.high) = (0.0, self.time.end);
        (self.hz.low, self.hz.high) = (0.0, self.hz.end);
    }

    /// Brings these stretches into view, with some room at the sides.
    pub fn see(&mut self, ranges: &[FrameRange]) {
        self.reset();
        let start = ranges.iter().map(|range| range.start).min();
        let end = ranges.iter().map(|range| range.end).max();
        if let (Some(start), Some(end)) = (start, end) {
            let (start, end) = (start as f64, end as f64);
            let room = 0.1 * (end - start);
            let length = (end - start + 2.0 * room).clamp(self.time.least, self.time.end);
            self.time.place(start - room, length);
        }
    }
}
