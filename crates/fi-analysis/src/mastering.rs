//! Loudness, dynamics, clipping, channels and average spectrum.

use std::collections::BTreeSet;

use ebur128::{Channel as Place, EbuR128, Mode};
use fi_decode::Samples;
use fi_dsp::PowerSpectrum;
use fi_model::{Band, FrameRange, Loudness, Marks, Mastering, Peak};

use crate::thresholds::{CLIP_LEVEL, CLIP_MIN_FRAMES, MARKS_KEPT};

/// The length of the frames of the average spectrum up to 48 kHz. It grows
/// with the rate, so that the bass is told apart as well in every file.
const SPECTRUM: usize = 8192;
/// The rates that the meter is made for.
const METER_RATES: std::ops::RangeInclusive<u32> = 8_000..=768_000;
/// How much of the curve is kept: a hundred hours. The place of the audio
/// after a gap is what the file says, and may be any.
const CURVE_SECONDS: usize = 360_000;

/// Measures a whole track, holding a tenth of a second of it.
pub struct MasteringMeter {
    rate: usize,
    /// `None` if the rate or the channels are beyond the standard.
    meter: Option<EbuR128>,
    channels: Vec<Channel>,
    /// What has come of the present tenth of a second, whose first frame is
    /// `start`.
    held: Vec<Vec<f32>>,
    start: u64,
    /// The tenths in a row, without a gap, up to now.
    in_a_row: usize,
    loudest: Option<Peak>,
    true_peak: Option<Peak>,
    curve: Vec<Option<f32>>,
    /// Left by left, right by right, and left by right.
    products: [f64; 3],
    differs: bool,
    /// The power of the last tenths, newest at the end.
    tenths: Vec<f64>,
    quietest: Option<f64>,
    spectrum: PowerSpectrum,
    spectrum_len: usize,
    power: Vec<f32>,
    power_sum: Vec<f64>,
    spectra: u64,
}

#[derive(Default)]
struct Channel {
    sum: f64,
    squares: f64,
    count: u64,
    peak: f32,
    /// The present block of 3 seconds, and the level and peak of each one
    /// before.
    block: (f64, f32, usize),
    blocks: Vec<(f64, f32)>,
    /// At the highest and at the lowest level.
    clips: [Clips; 2],
    /// The value of the last samples and how many there are.
    run: (f32, u32),
    /// What waits for a frame of the spectrum.
    waiting: Vec<f32>,
}

/// Flat stretches at the most extreme level so far.
#[derive(Default)]
struct Clips {
    level: f32,
    /// Hundredths of a second that have one.
    places: Vec<u32>,
    longest: u32,
}

impl MasteringMeter {
    pub fn new(rate: u32, channels: usize) -> Self {
        let times = rate.div_ceil(48_000).next_power_of_two().min(16);
        let spectrum_len = SPECTRUM * times as usize;
        let spectrum = PowerSpectrum::new(spectrum_len);
        Self {
            rate: rate as usize,
            meter: meter(rate, channels),
            channels: (0..channels).map(|_| Channel::default()).collect(),
            held: vec![Vec::new(); channels],
            start: 0,
            in_a_row: 0,
            loudest: None,
            true_peak: None,
            curve: Vec::new(),
            products: [0.0; 3],
            differs: false,
            tenths: Vec::new(),
            quietest: None,
            power: vec![0.0; spectrum.bins()],
            power_sum: vec![0.0; spectrum.bins()],
            spectrum,
            spectrum_len,
            spectra: 0,
        }
    }

    /// Adds a block that starts at a frame.
    pub fn add(&mut self, start: u64, samples: &Samples) {
        match samples {
            Samples::Int(block) => {
                self.gather(start, block, |v| (f64::from(*v) / 2f64.powi(31)) as f32);
            }
            // Invalid samples are a fault, reported apart.
            Samples::Float(block) => {
                self.gather(start, block, |v| if v.is_finite() { *v } else { 0.0 });
            }
        }
    }

    fn held(&self) -> usize {
        self.held.first().map_or(0, Vec::len)
    }

    fn tenth(&self) -> usize {
        (self.rate / 10).max(1)
    }

    fn gather<T>(&mut self, start: u64, block: &[Vec<T>], convert: impl Fn(&T) -> f32) {
        if start != self.start + self.held() as u64 {
            // Audio is missing in between.
            self.take();
            self.start = start;
            self.in_a_row = 0;
            self.tenths.clear();
            for channel in &mut self.channels {
                channel.run = (0.0, 0);
                channel.waiting.clear();
            }
        }
        let frames = block.first().map_or(0, Vec::len);
        let mut at = 0;
        while at < frames {
            let take = (self.tenth() - self.held()).min(frames - at);
            for (held, block) in self.held.iter_mut().zip(block) {
                let new = block.get(at..at + take).unwrap_or_default();
                held.extend(new.iter().map(&convert));
            }
            at += take;
            if self.held() == self.tenth() {
                self.take();
            }
        }
    }

    /// Measures what is held.
    fn take(&mut self) {
        let mut held = std::mem::take(&mut self.held);
        let frames = held.first().map_or(0, Vec::len);
        if frames > 0 {
            self.loudness(&held, frames);
            self.compare(&held, frames);
            for (channel, samples) in self.channels.iter_mut().zip(&held) {
                channel.add(samples, self.start, self.rate);
            }
            self.average_spectrum(&held);
            self.start += frames as u64;
        }
        held.iter_mut().for_each(Vec::clear);
        self.held = held;
    }

    fn loudness(&mut self, held: &[Vec<f32>], frames: usize) {
        let Some(meter) = &mut self.meter else {
            return;
        };
        let planes: Vec<&[f32]> = held.iter().map(Vec::as_slice).collect();
        if meter.add_frames_planar_f32(&planes).is_err() {
            return;
        }
        let peaks = (0..planes.len() as u32).filter_map(|n| meter.prev_true_peak(n).ok());
        let peak = decibels(peaks.fold(0.0, f64::max));
        if peak.is_finite() && self.true_peak.is_none_or(|before| peak > before.value) {
            self.true_peak = Some(Peak {
                value: peak,
                at: self.start,
            });
        }
        if frames == self.rate.div_euclid(10).max(1) {
            self.in_a_row += 1;
        }
        let end = self.start + frames as u64;
        let level = (self.in_a_row >= 30).then(|| meter.loudness_shortterm().ok());
        let level = level.flatten().map(|v| v as f32).filter(|v| v.is_finite());
        if let Some(value) = level
            && self.loudest.is_none_or(|before| value > before.value)
        {
            let at = end.saturating_sub(3 * self.rate as u64);
            self.loudest = Some(Peak { value, at });
        }
        // The value of a second is that of its last tenth.
        let second = ((end - 1) / self.rate.max(1) as u64) as usize;
        if self.curve.len() <= second && second < CURVE_SECONDS {
            self.curve.resize(second + 1, None);
        }
        if let Some(now) = self.curve.get_mut(second) {
            *now = level;
        }
    }

    fn compare(&mut self, held: &[Vec<f32>], frames: usize) {
        if let [left, right] = held {
            for (l, r) in left.iter().zip(right) {
                self.differs |= l != r;
                let (l, r) = (f64::from(*l), f64::from(*r));
                let [ll, rr, lr] = &mut self.products;
                *ll += l * l;
                *rr += r * r;
                *lr += l * r;
            }
        }
        let squares: f64 = held.iter().flatten().map(|v| f64::from(*v).powi(2)).sum();
        self.tenths.push(squares / (frames * held.len()) as f64);
        if self.tenths.len() > 4 {
            self.tenths.remove(0);
        }
        // Complete silence was put there, and says nothing of the noise.
        if self.tenths.len() == 4 && self.tenths.iter().all(|power| *power > 0.0) {
            let mean = self.tenths.iter().sum::<f64>() / 4.0;
            self.quietest = Some(self.quietest.map_or(mean, |before| before.min(mean)));
        }
    }

    fn average_spectrum(&mut self, held: &[Vec<f32>]) {
        for (channel, samples) in self.channels.iter_mut().zip(held) {
            channel.waiting.extend(samples);
            let whole = channel.waiting.len() / self.spectrum_len * self.spectrum_len;
            for frame in channel.waiting.chunks_exact(self.spectrum_len) {
                self.power.fill(0.0);
                self.spectrum.add(frame, &mut self.power);
                let sums = self.power_sum.iter_mut().zip(&self.power);
                sums.for_each(|(sum, power)| *sum += f64::from(*power));
                self.spectra += 1;
            }
            channel.waiting.drain(..whole);
        }
    }

    pub fn finish(mut self) -> Mastering {
        self.take();
        self.channels.iter_mut().for_each(Channel::end_block);
        let has_sound = |channel: &Channel| channel.peak > 0.0;
        if !self.channels.iter().any(has_sound) {
            return Mastering {
                silent: vec![true; self.channels.len()],
                offset: vec![0.0; self.channels.len()],
                curve: self.curve,
                ..Mastering::default()
            };
        }
        let meter = self.meter.as_ref();
        let integrated = meter.and_then(|meter| meter.loudness_global().ok());
        let range = meter.and_then(|meter| meter.loudness_range().ok());
        let loudness = integrated
            .filter(|v| v.is_finite())
            .map(|integrated| Loudness {
                integrated: integrated as f32,
                range: range.map(|v| v as f32).filter(|_| self.loudest.is_some()),
                loudest: self.loudest,
            });
        let channels = self.channels.iter();
        let ranges: Vec<f64> = channels
            .filter_map(|channel| channel.dynamic_range(3 * self.rate))
            .collect();
        let mean = ranges.iter().sum::<f64>() / ranges.len() as f64;
        // Below 0, the second highest peak is not of the loud passages: there
        // are too few of them. NaN if no channel has it.
        let dynamic_range = (mean >= 0.0).then_some(mean as f32);
        let clips = self.channels.iter().flat_map(|channel| &channel.clips);
        let places: BTreeSet<u32> = clips
            .clone()
            .flat_map(|clips| &clips.places)
            .copied()
            .collect();
        let hundredth = |n: u32| u64::from(n) * self.rate as u64 / 100;
        let range = |n: &u32| FrameRange {
            start: hundredth(*n),
            end: hundredth(n + 1),
        };
        let [ll, rr, lr] = self.products;
        let both = self.channels.len() == 2 && ll > 0.0 && rr > 0.0;
        let peak = self.channels.iter().fold(0.0f32, |max, c| max.max(c.peak));
        Mastering {
            loudness,
            true_peak: self.true_peak,
            sample_peak_db: Some(decibels(peak.into())),
            dynamic_range,
            clipping: Marks {
                ranges: places.iter().take(MARKS_KEPT).map(range).collect(),
                total: places.len() as u32,
            },
            clipped_longest: clips.map(|clips| clips.longest).max().unwrap_or(0),
            correlation: both.then(|| (lr / (ll * rr).sqrt()) as f32),
            balance_db: both.then(|| decibels((ll / rr).sqrt())),
            identical: both && !self.differs,
            silent: self.channels.iter().map(|c| c.peak == 0.0).collect(),
            offset: self
                .channels
                .iter()
                .map(|c| (c.sum / c.count.max(1) as f64) as f32)
                .collect(),
            quietest_db: self.quietest.map(|power| decibels(power.sqrt())),
            spectrum: self.bands(),
            curve: self.curve,
        }
    }

    /// The average spectrum in thirds of an octave around 1 kHz.
    fn bands(&self) -> Vec<Band> {
        if self.spectra == 0 {
            return Vec::new();
        }
        let width = self.rate as f64 / self.spectrum_len as f64;
        // A sine of full scale leaves 1 in its bin, and 1.5 in all of them.
        let full = 1.5 * self.spectra as f64;
        let mut bands = Vec::new();
        for n in -17..=20 {
            let hz = 1000.0 * 2f64.powf(f64::from(n) / 3.0);
            let edge = 2f64.powf(1.0 / 6.0);
            if hz * edge > self.rate as f64 / 2.0 {
                break;
            }
            let bin = |hz: f64| (hz / width).round() as usize;
            let from = bin(hz / edge);
            let bins = self.power_sum.get(from..bin(hz * edge).max(from + 1));
            let power: f64 = bins.unwrap_or_default().iter().sum();
            bands.push(Band {
                hz: hz as f32,
                db: (10.0 * (power / full).max(1e-20).log10()) as f32,
            });
        }
        bands
    }
}

impl Channel {
    fn add(&mut self, samples: &[f32], start: u64, rate: usize) {
        for (at, sample) in (start..).zip(samples) {
            let v = f64::from(*sample);
            self.sum += v;
            self.squares += v * v;
            let (squares, peak, frames) = &mut self.block;
            *squares += v * v;
            *peak = peak.max(sample.abs());
            *frames += 1;
            if *frames == 3 * rate {
                self.end_block();
            }
            self.follow(*sample, at, rate);
        }
        self.count += samples.len() as u64;
    }

    fn end_block(&mut self) {
        let (squares, peak, frames) = std::mem::take(&mut self.block);
        self.peak = self.peak.max(peak);
        if frames > 0 {
            self.blocks.push((2.0 * squares / frames as f64, peak));
        }
    }

    /// Looks for flat stretches.
    fn follow(&mut self, sample: f32, at: u64, rate: usize) {
        let level = sample.abs();
        if level < CLIP_LEVEL {
            self.run = (0.0, 0);
            return;
        }
        let run = if self.run.0 == sample {
            self.run.1 + 1
        } else {
            1
        };
        self.run = (sample, run);
        let [high, low] = &mut self.clips;
        let clips = if sample > 0.0 { high } else { low };
        if level > clips.level {
            // What was flat below the highest level was no limit.
            *clips = Clips {
                level,
                ..Clips::default()
            };
        }
        if level == clips.level && run >= CLIP_MIN_FRAMES {
            clips.longest = clips.longest.max(run);
            let first = at + 1 - u64::from(run);
            let place = (first * 100 / rate.max(1) as u64) as u32;
            if clips.places.last().is_none_or(|last| *last < place) {
                clips.places.push(place);
            }
        }
    }

    /// The DR of the channel. `None` without a whole block, or without two
    /// that have sound.
    fn dynamic_range(&self, block: usize) -> Option<f64> {
        if self.count < block as u64 {
            return None;
        }
        let mut levels: Vec<f64> = self.blocks.iter().map(|(level, _)| *level).collect();
        let mut peaks: Vec<f32> = self.blocks.iter().map(|(_, peak)| *peak).collect();
        levels.sort_by(|a, b| b.total_cmp(a));
        peaks.sort_by(|a, b| b.total_cmp(a));
        let loudest = levels.get(..(levels.len() / 5).max(1))?;
        let mean = loudest.iter().sum::<f64>() / loudest.len() as f64;
        let peak = peaks.get(1).or(peaks.first()).copied()?;
        let range = 20.0 * (f64::from(peak) / mean.sqrt()).log10();
        range.is_finite().then_some(range)
    }
}

/// `None` if the standard says nothing of the rate or the channels.
fn meter(rate: u32, channels: usize) -> Option<EbuR128> {
    if !METER_RATES.contains(&rate) {
        return None;
    }
    let mode = Mode::I | Mode::LRA | Mode::TRUE_PEAK | Mode::HISTOGRAM;
    let mut meter = EbuR128::new(u32::try_from(channels).ok()?, rate, mode).ok()?;
    let front = [Place::Left, Place::Right, Place::Center, Place::Unused];
    let sides = [Place::Mp090, Place::Mm090];
    // The order of WAV and FLAC. The library knows up to 5.1.
    let places = match channels {
        0..=6 => return Some(meter),
        7 => [&front[..], &[Place::Mp180], &sides].concat(),
        8 => [&front[..], &[Place::Mp135, Place::Mm135], &sides].concat(),
        _ => return None,
    };
    meter.set_channel_map(&places).ok()?;
    Some(meter)
}

fn decibels(amplitude: f64) -> f32 {
    (20.0 * amplitude.log10()) as f32
}
