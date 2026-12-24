use fi_analysis::DamageDetector;
use fi_decode::Samples;
use fi_model::{Damage, FrameRange};

use crate::support::{RATE, music};

const SECOND: usize = RATE as usize;

/// Finds damage in 16-bit audio, given in blocks of a size.
fn damage_in(channels: &[Vec<f32>], block: usize) -> Damage {
    let mut detector = DamageDetector::new(RATE, channels.len());
    let frames = channels[0].len();
    for start in (0..frames).step_by(block) {
        let end = (start + block).min(frames);
        let of = |channel: &Vec<f32>| {
            let samples = channel[start..end].iter();
            samples
                .map(|v| ((v * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i32) << 16)
                .collect()
        };
        let samples = Samples::Int(channels.iter().map(of).collect());
        detector.add(start as u64, &samples);
    }
    detector.finish()
}

fn damage(channels: &[Vec<f32>]) -> Damage {
    damage_in(channels, 4096)
}

fn silence(channels: &mut [Vec<f32>], from: usize, frames: usize) {
    for channel in channels {
        channel[from..from + frames].fill(0.0);
    }
}

fn is_near(range: FrameRange, from: usize, to: usize) -> bool {
    range.start.abs_diff(from as u64) <= 2 && range.end.abs_diff(to as u64) <= 2
}

#[test]
fn music_has_no_damage() {
    let damage = damage(&music(1, RATE, 10 * SECOND));
    assert_eq!(damage.dropouts.total, 0);
    assert_eq!(damage.stuck.total, 0);
    assert_eq!(damage.clicks.total, 0);
}

#[test]
fn d6_a_dropout_is_found_where_it_is_in_blocks_of_any_size() {
    let mut track = music(2, RATE, 8 * SECOND);
    silence(&mut track, 3 * SECOND, 441);
    silence(&mut track, 5 * SECOND, SECOND / 4);
    for block in [777, 4096, 3 * SECOND] {
        let found = damage_in(&track, block).dropouts;
        assert_eq!(found.total, 2, "{block}");
        assert!(is_near(found.ranges[0], 3 * SECOND, 3 * SECOND + 441));
        assert!(is_near(
            found.ranges[1],
            5 * SECOND,
            5 * SECOND + SECOND / 4
        ));
    }
}

#[test]
fn d6_pauses_fades_and_the_ends_are_not_dropouts() {
    let mut track = music(3, RATE, 8 * SECOND);
    // Both ends, a pause of a second, and a moment too short to be heard.
    silence(&mut track, 0, SECOND / 10);
    silence(&mut track, 8 * SECOND - 4000, 4000);
    silence(&mut track, 3 * SECOND, SECOND);
    silence(&mut track, 6 * SECOND, 20);
    // A fade out and in again around silence.
    for channel in &mut track {
        for n in 0..2 * SECOND / 10 {
            let distance = n.abs_diff(SECOND / 10) as f32 / (SECOND / 10) as f32;
            channel[5 * SECOND + n] *= (distance - 0.2).max(0.0).powi(3);
        }
    }
    assert_eq!(damage(&track).dropouts.total, 0);
}

#[test]
fn d7_a_wave_that_stays_is_found_and_clipping_is_not() {
    let mut track = music(4, RATE, 6 * SECOND);
    let loud = track[0].iter().fold(0.0f32, |max, v| max.max(v.abs()));
    track[0][2 * SECOND..2 * SECOND + 60].fill(loud * 0.3);
    track[1][4 * SECOND..4 * SECOND + 60].fill(loud * 1.2);
    let found = damage(&track).stuck;
    assert_eq!(found.total, 1);
    assert!(is_near(found.ranges[0], 2 * SECOND, 2 * SECOND + 60));
}

#[test]
fn d7_a_slow_quiet_wave_is_not_stuck() {
    let slow = |n: usize| (n as f32 * 0.002).sin() * 0.005;
    let track = vec![(0..4 * SECOND).map(slow).collect::<Vec<f32>>(); 2];
    assert_eq!(damage(&track).stuck.total, 0);
}

#[test]
fn d8_a_click_is_found_and_a_drum_is_not() {
    let mut track = music(5, RATE, 8 * SECOND);
    // In the second channel first, and one in both.
    track[1][2 * SECOND] += 0.4;
    track[0][4 * SECOND] -= 0.4;
    track[1][4 * SECOND] -= 0.4;
    // A sudden sound that goes on is not a click.
    for n in 0..2000 {
        let sound = 0.8 * (-(n as f32) / 300.0).exp() * (n as f32 * 1.9).sin();
        track[0][6 * SECOND + n] += sound;
    }
    // Nor is a step, as an edit leaves.
    for n in 0..200 {
        track[1][7 * SECOND + n] += 0.4 * (1.0 - n as f32 / 200.0);
    }
    let found = damage(&track).clicks;
    assert_eq!(found.total, 2, "{found:?}");
    assert!(is_near(found.ranges[0], 2 * SECOND, 2 * SECOND + 1));
    assert!(is_near(found.ranges[1], 4 * SECOND, 4 * SECOND + 1));
}

#[test]
fn d9_sound_at_the_ends_is_noted() {
    let track = music(6, RATE, 3 * SECOND);
    let cut = damage(&track);
    assert!(cut.starts_with_sound && cut.ends_with_sound);
    let mut whole = track.clone();
    silence(&mut whole, 0, 1000);
    for channel in &mut whole {
        for n in 0..SECOND {
            channel[2 * SECOND + n] *= 1.0 - n as f32 / SECOND as f32;
        }
    }
    let whole = damage(&whole);
    assert!(!whole.starts_with_sound && !whole.ends_with_sound);
}

#[test]
fn missing_audio_is_not_taken_for_damage_of_the_sound() {
    let track = music(7, RATE, 4 * SECOND);
    let mut detector = DamageDetector::new(RATE, 2);
    let int = |range: std::ops::Range<usize>| {
        let of = |c: &Vec<f32>| -> Vec<i32> {
            let samples = c[range.clone()].iter();
            samples.map(|v| ((v * 32_768.0) as i32) << 16).collect()
        };
        Samples::Int(track.iter().map(of).collect())
    };
    detector.add(0, &int(0..SECOND));
    detector.add(2 * SECOND as u64, &int(2 * SECOND..4 * SECOND));
    let damage = detector.finish();
    assert_eq!((damage.clicks.total, damage.dropouts.total), (0, 0));
}

#[test]
fn a_very_short_or_empty_track_is_no_trouble() {
    for frames in [0, 1, 5, 100] {
        damage(&music(8, RATE, frames.max(1)).map_frames(frames));
    }
}

trait MapFrames {
    fn map_frames(self, frames: usize) -> Self;
}

impl MapFrames for Vec<Vec<f32>> {
    fn map_frames(mut self, frames: usize) -> Self {
        self.iter_mut().for_each(|channel| channel.truncate(frames));
        self
    }
}

#[test]
fn a_very_low_rate_ends() {
    for rate in [1, 50, 90, 1000] {
        let mut detector = DamageDetector::new(rate, 1);
        let samples = Samples::Float(music(9, RATE, 5000)[..1].to_vec());
        detector.add(0, &samples);
        detector.finish();
    }
}

#[test]
fn d7_flat_waves_are_not_stuck() {
    let level = |n: usize| 0.9 - 0.2 * (n * 4 / SECOND % 4) as f32;
    let square = |n: usize| {
        if (n / 50).is_multiple_of(2) {
            level(n)
        } else {
            -level(n)
        }
    };
    let sine = |n: usize, level: f32| (n as f32 * 0.03).sin() * level;
    let coarse = |n: usize| (sine(n, 0.1 + 0.1 * level(n)) * 128.0).round() / 128.0;
    let held = |n: usize| sine(n / 40 * 40, level(n));
    let of = |wave: &dyn Fn(usize) -> f32| vec![(0..8 * SECOND).map(wave).collect::<Vec<f32>>()];
    for (name, track) in [
        ("square", of(&square)),
        ("8 bits", of(&coarse)),
        ("held", of(&held)),
    ] {
        assert_eq!(damage(&track).stuck.total, 0, "{name}");
    }
}

#[test]
fn d6_a_dropout_is_found_beside_a_silent_channel() {
    let mut track = music(10, RATE, 5 * SECOND);
    silence(&mut track, 2 * SECOND, 441);
    track[0].fill(0.0);
    let found = damage(&track).dropouts;
    assert_eq!(found.total, 1);
    assert!(is_near(found.ranges[0], 2 * SECOND, 2 * SECOND + 441));
}

#[test]
fn invalid_samples_are_not_silence() {
    let mut track = music(11, RATE, 3 * SECOND);
    for channel in &mut track {
        channel[SECOND..SECOND + 441].fill(f32::NAN);
    }
    let mut detector = DamageDetector::new(RATE, 2);
    detector.add(0, &Samples::Float(track));
    let found = detector.finish();
    assert_eq!((found.dropouts.total, found.clicks.total), (0, 0));
    assert!(found.starts_with_sound && found.ends_with_sound);
}
