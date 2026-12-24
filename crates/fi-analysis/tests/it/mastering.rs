use std::f64::consts::TAU;

use fi_analysis::MasteringMeter;
use fi_decode::Samples;
use fi_model::Mastering;

use crate::support::{RATE, Random};

const HIGH: u32 = 48_000;

fn measure_in(channels: &[Vec<f32>], rate: u32, block: usize) -> Mastering {
    let mut meter = MasteringMeter::new(rate, channels.len());
    let frames = channels[0].len();
    for start in (0..frames).step_by(block) {
        let end = (start + block).min(frames);
        let samples = channels.iter().map(|c| c[start..end].to_vec()).collect();
        meter.add(start as u64, &Samples::Float(samples));
    }
    meter.finish()
}

fn measure(channels: &[Vec<f32>], rate: u32) -> Mastering {
    measure_in(channels, rate, 4096)
}

fn amplitude(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

/// Tones of 1 kHz one after another: seconds and level. The same in both
/// channels.
fn tones(parts: &[(f64, f64)]) -> Vec<Vec<f32>> {
    let mut one = Vec::new();
    for (seconds, db) in parts {
        let frames = (seconds * f64::from(HIGH)).round() as usize;
        for _ in 0..frames {
            let phase = one.len() as f64 * 1000.0 / f64::from(HIGH);
            one.push(((phase * TAU).sin() * amplitude(*db)) as f32);
        }
    }
    vec![one; 2]
}

const SILENCE: f64 = -300.0;

fn integrated(parts: &[(f64, f64)]) -> f32 {
    measure(&tones(parts), HIGH).loudness.unwrap().integrated
}

fn assert_near(value: f32, expected: f32, tolerance: f32) {
    let is_near = (value - expected).abs() <= tolerance;
    assert!(is_near, "{value} is not {expected} ±{tolerance}");
}

#[test]
fn ebu_3341_integrated_loudness() {
    let quiet = (10.0, -36.0);
    for (parts, expected) in [
        (&[(20.0, -23.0)][..], -23.0),
        (&[(20.0, -33.0)], -33.0),
        (&[quiet, (60.0, -23.0), quiet], -23.0),
        (
            &[(10.0, -72.0), quiet, (60.0, -23.0), quiet, (10.0, -72.0)],
            -23.0,
        ),
        (&[(20.0, -26.0), (20.1, -20.0), (20.0, -26.0)], -23.0),
    ] {
        assert_near(integrated(parts), expected, 0.1);
    }
}

#[test]
fn ebu_3341_loudest_three_seconds() {
    let loudest = |parts: &[(f64, f64)]| {
        let loudness = measure(&tones(parts), HIGH).loudness.unwrap();
        loudness.loudest.unwrap()
    };
    let both = [(1.34, -20.0), (1.66, -30.0)].repeat(5);
    assert_near(loudest(&both).value, -23.0, 0.1);
    for i in [0, 1, 7, 19] {
        let wait = f64::from(i) * 0.15;
        let found = loudest(&[(wait, SILENCE), (3.0, -23.0), (1.0, SILENCE)]);
        assert_near(found.value, -23.0, 0.1);
        assert_near(found.at as f32 / HIGH as f32, wait as f32, 0.11);
    }
}

#[test]
fn ebu_3342_loudness_range() {
    let steps = |levels: &[f64]| levels.iter().map(|db| (20.0, *db)).collect::<Vec<_>>();
    for (levels, expected) in [
        (&[-20.0, -30.0][..], 10.0),
        (&[-20.0, -15.0], 5.0),
        (&[-40.0, -20.0], 20.0),
        (&[-50.0, -35.0, -20.0, -35.0, -50.0], 15.0),
    ] {
        let loudness = measure(&tones(&steps(levels)), HIGH).loudness.unwrap();
        assert_near(loudness.range.unwrap(), expected, 1.0);
    }
}

#[test]
fn ebu_3341_true_peak() {
    for (part, amplitude, degrees, expected) in [
        (4.0, 0.5, 0.0, -6.0f32),
        (4.0, 0.5, 45.0, -6.0),
        (6.0, 0.5, 60.0, -6.0),
        (8.0, 0.5, 67.5, -6.0),
        (4.0, 1.41, 45.0, 3.0),
    ] {
        let frames = HIGH as usize;
        let fade = f64::from(HIGH) / 100.0;
        let wave = |n: usize| {
            let edge = (n.min(frames - 1 - n) as f64 / fade).min(1.0);
            let phase = n as f64 / part + degrees / 360.0;
            ((phase * TAU).sin() * amplitude * edge) as f32
        };
        let tone: Vec<f32> = (0..frames).map(wave).collect();
        let peak = measure(&[tone.clone(), tone], HIGH).true_peak.unwrap();
        let error = peak.value - expected;
        assert!(
            (-0.4..=0.2).contains(&error),
            "{} for {expected}",
            peak.value
        );
    }
}

/// The DR of one channel as it is defined.
fn defined_dr(channel: &[f32], rate: u32) -> f64 {
    let blocks = channel.chunks(3 * rate as usize);
    let (mut levels, mut peaks) = (Vec::new(), Vec::new());
    for block in blocks {
        let squares: f64 = block.iter().map(|v| f64::from(*v).powi(2)).sum();
        levels.push((2.0 * squares / block.len() as f64).sqrt());
        peaks.push(block.iter().fold(0.0, |max, v| f64::from(v.abs()).max(max)));
    }
    levels.sort_by(|a, b| b.total_cmp(a));
    peaks.sort_by(|a, b| b.total_cmp(a));
    let loudest = &levels[..(levels.len() / 5).max(1)];
    let mean = loudest.iter().map(|v| v * v).sum::<f64>() / loudest.len() as f64;
    20.0 * (peaks[1] / mean.sqrt()).log10()
}

fn noise(seed: u64, frames: usize, level: impl Fn(usize) -> f32) -> Vec<f32> {
    let mut random = Random::new(seed);
    (0..frames)
        .map(|n| random.gauss() as f32 * level(n))
        .collect()
}

#[test]
fn dynamic_range_is_that_of_its_definition() {
    let frames = 40 * RATE as usize;
    let swell = |n: usize| 0.01 + 0.08 * (n as f32 / 200_000.0).sin().abs();
    let channels = [noise(1, frames, swell), noise(2, frames, |_| 0.05)];
    let expected = channels.iter().map(|c| defined_dr(c, RATE)).sum::<f64>() / 2.0;
    for block in [1000, 4096, 500_000] {
        let found = measure_in(&channels, RATE, block).dynamic_range.unwrap();
        assert_near(found, expected as f32, 0.02);
    }
}

#[test]
fn silence_and_very_short_tracks_have_no_figures() {
    let silence = measure(&vec![vec![0.0; 10 * RATE as usize]; 2], RATE);
    assert_eq!(silence.loudness, None);
    assert_eq!(silence.dynamic_range, None);
    assert_eq!(silence.true_peak, None);
    assert_eq!(silence.correlation, None);
    assert_eq!(silence.silent, [true, true]);
    assert!(!silence.identical);
    for frames in [0, 1, 100, 30_000] {
        let short = measure(&[noise(3, frames, |_| 0.1)], RATE);
        assert_eq!(short.dynamic_range, None);
        assert!(short.loudness.is_none_or(|l| l.range.is_none()));
    }
}

#[test]
fn a_float_file_can_go_over_full_scale_and_hold_nonsense() {
    let mut track = vec![noise(4, 5 * RATE as usize, |_| 0.1); 2];
    track[0][RATE as usize] = 2.0;
    track[0][1000] = f32::NAN;
    track[1][2000] = f32::INFINITY;
    let measured = measure(&track, RATE);
    assert_near(measured.sample_peak_db.unwrap(), 6.02, 0.01);
    let peak = measured.true_peak.unwrap();
    assert_near(peak.value, 6.02, 0.3);
    assert!(peak.at.abs_diff(u64::from(RATE)) < u64::from(RATE) / 5);
    assert!(measured.loudness.unwrap().integrated.is_finite());
}

#[test]
fn any_rate_and_number_of_channels_is_measured() {
    for (rate, channels) in [(8_000, 1), (44_100, 1), (96_000, 6), (384_000, 2)] {
        let track = vec![noise(5, 4 * rate as usize, |_| 0.1); channels];
        let measured = measure(&track, rate);
        assert!(measured.loudness.is_some(), "{rate}");
        assert!(measured.dynamic_range.is_some(), "{rate}");
        assert_eq!(measured.offset.len(), channels);
    }
}

#[test]
fn flat_tops_are_clipping() {
    let mut track = vec![noise(6, 10 * RATE as usize, |_| 0.02); 2];
    let second = RATE as usize;
    // The same moment in both channels, and another one below.
    track[0][2 * second..2 * second + 12].fill(0.99);
    track[1][2 * second + 3..2 * second + 8].fill(0.98);
    track[1][5 * second..5 * second + 4].fill(-0.97);
    let measured = measure(&track, RATE);
    assert_eq!(measured.clipping.total, 2);
    assert_eq!(measured.clipped_longest, 12);
    let start = measured.clipping.ranges[1].start;
    assert!(start.abs_diff(5 * u64::from(RATE)) < u64::from(RATE) / 100);
}

#[test]
fn what_is_flat_below_the_peak_or_quiet_is_not_clipping() {
    let square = |n: usize| {
        if (n / 50).is_multiple_of(2) {
            0.5
        } else {
            -0.5
        }
    };
    let square: Vec<f32> = (0..4 * RATE as usize).map(square).collect();
    assert_eq!(measure(&[square], RATE).clipping.total, 0);
    let mut track = noise(7, 4 * RATE as usize, |_| 0.02);
    track[10_000..10_010].fill(0.93);
    track[50_000] = 0.99;
    assert_eq!(measure(&[track], RATE).clipping.total, 0);
}

#[test]
fn channels_are_compared() {
    let frames = 5 * RATE as usize;
    let left = noise(8, frames, |_| 0.1);
    let scaled = |by: f32| left.iter().map(|v| v * by).collect::<Vec<f32>>();
    let of = |right: Vec<f32>| measure(&[left.clone(), right], RATE);
    let same = of(left.clone());
    assert!(same.identical);
    assert_near(same.correlation.unwrap(), 1.0, 1e-4);
    let opposite = of(scaled(-1.0));
    assert!(!opposite.identical);
    assert_near(opposite.correlation.unwrap(), -1.0, 1e-4);
    let quieter = of(scaled(0.5));
    assert_near(quieter.balance_db.unwrap(), 6.02, 0.01);
    let other = of(noise(9, frames, |_| 0.1));
    assert_near(other.correlation.unwrap(), 0.0, 0.02);
    let one = of(vec![0.0; frames]);
    assert_eq!(one.silent, [false, true]);
    assert_eq!((one.correlation, one.balance_db), (None, None));
}

#[test]
fn offset_and_quietest_moment() {
    let frames = 6 * RATE as usize;
    let second = RATE as usize;
    let level = |n: usize| {
        if (3 * second..4 * second).contains(&n) {
            0.001
        } else {
            0.1
        }
    };
    let mut track = noise(10, frames, level);
    // Complete silence is not noise.
    track[5 * second..].fill(0.0);
    assert_near(
        measure(&[track.clone()], RATE).quietest_db.unwrap(),
        -60.0,
        0.3,
    );
    track.iter_mut().for_each(|v| *v += 0.02);
    assert_near(measure(&[track], RATE).offset[0], 0.02, 0.001);
}

#[test]
fn the_spectrum_is_in_thirds_of_an_octave() {
    let white = measure(&[noise(11, 20 * RATE as usize, |_| 0.1)], RATE).spectrum;
    let at = |hz: f32| {
        white
            .iter()
            .min_by(|a, b| (a.hz - hz).abs().total_cmp(&(b.hz - hz).abs()))
    };
    // Each octave has twice the width.
    let rise = at(8000.0).unwrap().db - at(1000.0).unwrap().db;
    assert_near(rise, 9.0, 0.5);
    let tone = |n: usize| ((n as f64 * 1000.0 / f64::from(RATE)) * TAU).sin() as f32;
    let tone: Vec<f32> = (0..10 * RATE as usize).map(tone).collect();
    let tone = measure(&[tone], RATE).spectrum;
    let top = tone.iter().max_by(|a, b| a.db.total_cmp(&b.db)).unwrap();
    assert_near(top.hz, 1000.0, 1.0);
    assert_near(top.db, 0.0, 0.1);
}

#[test]
fn the_curve_has_a_value_for_each_second_even_after_a_gap() {
    let part = |seed| vec![noise(seed, 5 * RATE as usize, |_| 0.1); 2];
    let mut meter = MasteringMeter::new(RATE, 2);
    meter.add(0, &Samples::Float(part(12)));
    meter.add(8 * u64::from(RATE), &Samples::Float(part(13)));
    let curve = meter.finish().curve;
    assert_eq!(curve.len(), 13);
    let known: Vec<bool> = curve.iter().map(Option::is_some).collect();
    assert!(!known[0] && known[4] && !known[6] && known[12], "{known:?}");
}

#[test]
fn a_jump_of_years_does_not_take_memory() {
    let rate = 8_000;
    let mut meter = MasteringMeter::new(rate, 1);
    let block = || Samples::Float(vec![noise(20, 5 * rate as usize, |_| 0.1)]);
    meter.add(0, &block());
    meter.add(1 << 43, &block());
    let measured = meter.finish();
    assert!(measured.curve.len() < 1_000_000);
    assert!(measured.loudness.is_some());
}

#[test]
fn rates_below_those_of_the_standard_have_no_loudness() {
    for rate in [16, 17, 45, 99, 2_000, 7_999] {
        let track = noise(21, 100 * rate as usize, |_| 0.1);
        let measured = measure(&[track], rate);
        assert_eq!((measured.loudness, measured.true_peak), (None, None));
        assert!(measured.dynamic_range.is_some(), "{rate}");
    }
}

#[test]
fn a_channel_with_one_sound_does_not_hide_the_dynamic_range() {
    let frames = 30 * RATE as usize;
    let music = noise(22, frames, |_| 0.1);
    let mut hit = vec![0.0; frames];
    hit[4 * RATE as usize] = 0.5;
    let alone = measure(std::slice::from_ref(&music), RATE)
        .dynamic_range
        .unwrap();
    let both = measure(&[music, hit.clone()], RATE).dynamic_range.unwrap();
    assert_near(both, alone, 1e-3);
    // With nothing else there is no second peak to measure it by.
    assert_eq!(measure(&[hit], RATE).dynamic_range, None);
}

#[test]
fn a_dynamic_range_below_zero_means_nothing() {
    let loud = 3 * RATE as usize;
    let track = noise(23, 8 * RATE as usize, |n| if n < loud { 0.1 } else { 1e-3 });
    assert_eq!(measure(&[track], RATE).dynamic_range, None);
}

#[test]
fn the_bass_of_the_spectrum_does_not_depend_on_the_rate() {
    let level = |rate: u32, hz: f64| {
        let frames = 5 * rate as usize;
        let tone = |n: usize| ((n as f64 * 63.0 / f64::from(rate)) * TAU).sin() as f32;
        let bands = measure(&[(0..frames).map(tone).collect()], rate).spectrum;
        let near = |b: &&fi_model::Band| (f64::from(b.hz) - hz).abs() < 2.0;
        bands.iter().find(near).unwrap().db
    };
    for rate in [44_100, 96_000, 192_000, 384_000] {
        assert_near(level(rate, 63.0), 0.0, 1.0);
        assert!(level(rate, 31.5) < -40.0, "{rate}: {}", level(rate, 31.5));
        assert!(level(rate, 125.0) < -40.0, "{rate}");
    }
}

#[test]
fn every_channel_of_6_1_and_7_1_counts_but_the_bass_one() {
    let sound = noise(24, 5 * RATE as usize, |_| 0.1);
    let of = |channels: usize, n: usize| {
        let mut track = vec![vec![0.0; sound.len()]; channels];
        track[n] = sound.clone();
        measure(&track, RATE).loudness.map(|l| l.integrated)
    };
    let front = of(2, 0).unwrap();
    // The sides count 1.5 dB more (ITU-R BS.1770-4, table 3).
    let expected = [
        (7, vec![0.0, 0.0, 0.0, f32::NAN, 0.0, 1.5, 1.5]),
        (8, vec![0.0, 0.0, 0.0, f32::NAN, 0.0, 0.0, 1.5, 1.5]),
    ];
    for (channels, gains) in expected {
        for (n, gain) in gains.into_iter().enumerate() {
            match of(channels, n) {
                Some(level) => assert_near(level, front + gain, 0.05),
                None => assert!(gain.is_nan(), "{n} of {channels}"),
            }
        }
    }
}
