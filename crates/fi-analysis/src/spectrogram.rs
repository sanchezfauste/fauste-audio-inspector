//! The level of every frequency over time, to look at.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_decode::{Decoder, OpenError, Samples};
use fi_dsp::PowerSpectrum;
use fi_model::FrameRange;

/// The frames of one transform.
const LEN: usize = 1024;
/// The least distance between transforms: a closer look shows nothing new.
const MIN_HOP: u64 = 32;
/// The largest: half of a transform, so that no sound falls between two.
const MAX_HOP: u64 = LEN as u64 / 2;
/// Steps in a decibel.
const STEPS: f32 = 2.0;

/// The levels of a stretch of a file, in at most [`Self::MAX_COLUMNS`]
/// columns. A column shows the highest level in its time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spectrogram {
    pub range: FrameRange,
    pub sample_rate: u32,
    /// The frames in a column.
    span: u64,
    /// By channel, then column, then row: steps below full scale.
    cells: Vec<Vec<u8>>,
    /// The mean power of all the channels.
    mean: Vec<u8>,
}

impl Spectrogram {
    pub const MAX_COLUMNS: usize = 1024;
    /// From 0 Hz to half of the sample rate, both included.
    pub const ROWS: usize = LEN / 2 + 1;
    /// The lowest level, in dBFS. Silence has it too.
    pub const LOWEST: f32 = -(u8::MAX as f32) / STEPS;

    pub fn channels(&self) -> usize {
        self.cells.len()
    }

    pub fn columns(&self) -> usize {
        self.cells
            .first()
            .map_or(0, |cells| cells.len() / Self::ROWS)
    }

    /// The time of a column.
    pub fn column_range(&self, column: usize) -> FrameRange {
        let edge = |column: usize| {
            let frames = self.span.saturating_mul(column as u64);
            self.range.start.saturating_add(frames).min(self.range.end)
        };
        FrameRange {
            start: edge(column),
            end: edge(column + 1),
        }
    }

    /// The frequency of a row.
    pub fn row_hz(&self, row: usize) -> f32 {
        row as f32 * self.sample_rate as f32 / LEN as f32
    }

    /// A level in dBFS, where a full-scale sine has 0; without a channel, the
    /// mean power of all.
    pub fn level(&self, channel: Option<usize>, column: usize, row: usize) -> Option<f32> {
        if row >= Self::ROWS {
            return None;
        }
        let at = column.checked_mul(Self::ROWS)? + row;
        let of = |cells: &Vec<u8>| cells.get(at).map(|step| -f32::from(*step) / STEPS);
        match channel {
            Some(channel) => self.cells.get(channel).and_then(of),
            None => of(&self.mean),
        }
    }
}

/// Computes the spectrogram of a file, or of a range of it, which is cut to
/// what the file has. `None` when `cancel` was set.
pub fn spectrogram(
    path: &Path,
    range: Option<FrameRange>,
    cancel: &AtomicBool,
) -> Result<Option<Spectrogram>, OpenError> {
    let mut decoder = Decoder::open(path)?;
    let info = decoder.info().clone();
    let wanted = range.unwrap_or(FrameRange {
        start: 0,
        end: u64::MAX,
    });
    let mut grid = Grid::new(usize::from(info.channels), wanted);
    // The transform of the first column reaches back.
    let from = wanted.start.saturating_sub(MAX_HOP);
    let to = wanted.end.saturating_add(MAX_HOP);
    let mut end = 0;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let Some(block) = decoder.next_block() else {
            break;
        };
        end = block.start + block.frames as u64;
        if block.start >= to {
            break;
        }
        let skip = from.saturating_sub(block.start).min(block.frames as u64) as usize;
        let start = block.start + skip as u64;
        match block.samples {
            Samples::Int(channels) => grid.add(start, channels, skip, |v| {
                (f64::from(*v) / 2f64.powi(31)) as f32
            }),
            Samples::Float(channels) => {
                grid.add(
                    start,
                    channels,
                    skip,
                    |v| {
                        if v.is_finite() { *v } else { 0.0 }
                    },
                )
            }
        }
    }
    Ok(Some(grid.finish(info.sample_rate, end)))
}

/// Columns being filled.
struct Grid {
    wanted: FrameRange,
    spectrum: PowerSpectrum,
    hop: u64,
    /// The hops in a column.
    joined: u64,
    /// The next hop; its transform is centred on it.
    next: u64,
    /// The audio that the next transforms need, by channel.
    audio: Vec<Vec<f32>>,
    /// The position of the first frame in `audio`, moved half a transform on,
    /// so that it is never negative.
    audio_start: u64,
    /// The highest power of the column being filled, by channel.
    power: Vec<Vec<f32>>,
    column: usize,
    cells: Vec<Vec<u8>>,
}

impl Grid {
    fn new(channels: usize, wanted: FrameRange) -> Self {
        let length = wanted.end.saturating_sub(wanted.start);
        let columns = Spectrogram::MAX_COLUMNS as u64;
        let spectrum = PowerSpectrum::new(LEN);
        Self {
            hop: length.div_ceil(columns).clamp(MIN_HOP, MAX_HOP),
            joined: 1,
            next: 0,
            audio: vec![Vec::new(); channels],
            audio_start: 0,
            power: vec![vec![0.0; spectrum.bins()]; channels],
            column: 0,
            cells: vec![Vec::new(); channels],
            spectrum,
            wanted,
        }
    }

    fn add<T>(
        &mut self,
        start: u64,
        channels: &[Vec<T>],
        skip: usize,
        convert: impl Fn(&T) -> f32,
    ) {
        if channels.first().is_none_or(|c| c.len() <= skip) {
            return;
        }
        let half = MAX_HOP;
        let held = self.audio.first().map_or(0, Vec::len);
        if held == 0 || self.audio_start + held as u64 != start + half {
            // The beginning, or audio is missing before this. Silence takes
            // its place, only as far as the transforms reach.
            self.end_audio();
            for audio in &mut self.audio {
                audio.clear();
                audio.resize(half as usize, 0.0);
            }
            self.audio_start = start;
            let ahead = start.saturating_sub(self.wanted.start);
            self.next = self.next.max(ahead.div_ceil(self.hop));
        }
        for (audio, channel) in self.audio.iter_mut().zip(channels) {
            audio.extend(channel.iter().skip(skip).map(&convert));
        }
        self.transform();
    }

    /// Lets the last frames reach the middle of a transform.
    fn end_audio(&mut self) {
        if self.audio.first().is_none_or(Vec::is_empty) {
            return;
        }
        for audio in &mut self.audio {
            audio.resize(audio.len() + MAX_HOP as usize - 1, 0.0);
        }
        self.transform();
    }

    /// Every transform that the held audio allows.
    fn transform(&mut self) {
        let held = self.audio.first().map_or(0, Vec::len);
        loop {
            // Both are half a transform on, so this is the first frame.
            let centre = self.wanted.start + self.next * self.hop;
            let at = centre.saturating_sub(self.audio_start) as usize;
            if centre >= self.wanted.end || at.saturating_add(LEN) > held {
                let done = at.min(held);
                self.audio.iter_mut().for_each(|a| drop(a.drain(..done)));
                self.audio_start += done as u64;
                return;
            }
            self.go_to_column();
            let mut power = vec![0.0; self.spectrum.bins()];
            for (audio, highest) in self.audio.iter().zip(&mut self.power) {
                power.fill(0.0);
                let frame = audio.get(at..at + LEN).unwrap_or_default();
                self.spectrum.add(frame, &mut power);
                for (high, new) in highest.iter_mut().zip(&power) {
                    *high = high.max(*new);
                }
            }
            self.next += 1;
        }
    }

    /// Makes room for the next hop, and writes the column before it.
    fn go_to_column(&mut self) {
        if (self.next / self.joined) as usize == self.column {
            return;
        }
        self.write();
        while self.next / self.joined >= Spectrogram::MAX_COLUMNS as u64 {
            self.joined *= 2;
            self.cells.iter_mut().for_each(join);
        }
        self.column = (self.next / self.joined) as usize;
    }

    /// Writes the column being filled, keeping what is louder in it.
    fn write(&mut self) {
        let start = self.column * Spectrogram::ROWS;
        for (cells, power) in self.cells.iter_mut().zip(&mut self.power) {
            let end = start + Spectrogram::ROWS;
            cells.resize(cells.len().max(end), u8::MAX);
            let column = cells.get_mut(start..end).unwrap_or_default();
            for (cell, power) in column.iter_mut().zip(power) {
                *cell = (*cell).min(steps(*power));
                *power = 0.0;
            }
        }
    }

    fn finish(mut self, sample_rate: u32, end: u64) -> Spectrogram {
        self.end_audio();
        let end = self.wanted.end.min(end).max(self.wanted.start);
        let range = FrameRange {
            start: self.wanted.start,
            end,
        };
        let span = self.hop * self.joined;
        let columns = (end - range.start).div_ceil(span) as usize;
        if self.next > 0 {
            self.write();
        }
        for cells in &mut self.cells {
            cells.resize(columns * Spectrogram::ROWS, u8::MAX);
        }
        Spectrogram {
            mean: mean(&self.cells),
            range,
            sample_rate,
            span,
            cells: self.cells,
        }
    }
}

/// The mean power of the channels. The lowest level stands for silence.
fn mean(channels: &[Vec<u8>]) -> Vec<u8> {
    let powers: Vec<f32> = (0..=u8::MAX)
        .map(|step| match step {
            u8::MAX => 0.0,
            _ => 10f32.powf(-f32::from(step) / STEPS / 10.0),
        })
        .collect();
    let power = |cells: &Vec<u8>, at| {
        let step = cells.get(at).copied().unwrap_or(u8::MAX);
        powers.get(usize::from(step)).copied().unwrap_or(0.0)
    };
    let cells = channels.first().map_or(0, Vec::len);
    (0..cells)
        .map(|at| {
            let sum: f32 = channels.iter().map(|cells| power(cells, at)).sum();
            steps(sum / channels.len() as f32)
        })
        .collect()
}

/// A power as steps below full scale.
fn steps(power: f32) -> u8 {
    let steps = (-10.0 * STEPS * power.log10()).round();
    steps.clamp(0.0, f32::from(u8::MAX)) as u8
}

/// Joins the columns in pairs.
fn join(cells: &mut Vec<u8>) {
    let rows = Spectrogram::ROWS;
    let pairs = cells.chunks(2 * rows).flat_map(|pair| {
        let (one, other) = pair.split_at(rows.min(pair.len()));
        let other = other.iter().chain(std::iter::repeat(&u8::MAX));
        one.iter().zip(other).map(|(a, b)| *a.min(b))
    });
    *cells = pairs.collect();
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn damage_does_not_move_what_follows() {
        let whole = FrameRange {
            start: 0,
            end: u64::MAX,
        };
        let mut grid = Grid::new(1, whole);
        let silence = [vec![0.0f32; 50_000]];
        let mut click = silence.clone();
        *click.first_mut().unwrap().get_mut(25_000).unwrap() = 0.9;
        grid.add(0, &silence, 0, |v| *v);
        // 1 000 000 frames are missing.
        grid.add(1_050_000, &click, 0, |v| *v);
        let done = grid.finish(44_100, 1_100_000);
        let loud = |c: &usize| done.level(None, *c, 200).unwrap() > -62.0;
        let at = done.column_range((0..done.columns()).find(loud).unwrap());
        assert!(at.start <= 1_075_512 && at.end >= 1_074_488, "{at:?}");
        assert_eq!(done.column_range(done.columns() - 1).end, 1_100_000);
    }

    #[test]
    fn a_false_position_ends_soon_and_stays_small() {
        let whole = FrameRange {
            start: 0,
            end: u64::MAX,
        };
        let mut grid = Grid::new(1, whole);
        grid.add(0, &[vec![0.5f32; 5_000]], 0, |v| *v);
        grid.add(1 << 60, &[vec![0.5f32; 5_000]], 0, |v| *v);
        let done = grid.finish(44_100, (1 << 60) + 5_000);
        assert!(done.columns() <= Spectrogram::MAX_COLUMNS);
    }
}
