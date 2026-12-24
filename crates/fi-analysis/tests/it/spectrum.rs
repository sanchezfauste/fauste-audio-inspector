use fi_analysis::{
    HoleDetector, Part, PartWall, SpectrumDetector, combine_cutoffs, combine_holes, combine_walls,
};
use fi_model::{BandHoles, Cutoff, RateWall};

use crate::support::{RATE, Random, doubled, low_pass, music, parts, rounded};

const LEN: usize = 5 * Part::FRAMES;

fn cutoff(channels: &[Vec<f32>], rate: u32) -> Option<Cutoff> {
    let mut detector = SpectrumDetector::new(rate);
    let found: Vec<_> = parts(channels, Part::FRAMES)
        .iter()
        .map(|part| (part.range(), detector.part(part).cutoff().ok()))
        .collect();
    combine_cutoffs(&found)
}

fn wall(channels: &[Vec<f32>], rate: u32) -> Option<RateWall> {
    let mut detector = SpectrumDetector::new(rate);
    let found: Vec<_> = parts(channels, Part::FRAMES)
        .iter()
        .map(|part| (part.range(), detector.part(part).rate_wall().ok()))
        .collect();
    combine_walls(&found)
}

fn holes(channels: &[Vec<f32>]) -> Option<BandHoles> {
    let mut detector = HoleDetector::new(RATE);
    let found: Vec<_> = parts(channels, Part::FRAMES)
        .iter()
        .map(|part| (part.range(), detector.part(part)))
        .collect();
    combine_holes(&found)
}

/// A high band, switched on and off by `open` at each frame.
fn switched(open: impl Fn(usize) -> bool) -> Vec<Vec<f32>> {
    let track = music(4, RATE, LEN);
    let low = low_pass(&track, RATE, 13_000.0);
    let mix = |(track, low): (&Vec<f32>, &Vec<f32>)| {
        let pairs = track.iter().zip(low).enumerate();
        pairs
            .map(|(n, (t, l))| if open(n) { *t } else { *l })
            .collect()
    };
    rounded(track.iter().zip(&low).map(mix).collect())
}

#[test]
fn a_steep_low_pass_is_a_wall_at_its_frequency() {
    for hz in [16_000, 19_000] {
        let track = rounded(low_pass(&music(1, RATE, LEN), RATE, f64::from(hz)));
        let cutoff = cutoff(&track, RATE).unwrap();
        assert!(cutoff.hz.abs_diff(hz) <= 150, "{cutoff:?}");
        assert_eq!(cutoff.share.parts, cutoff.share.of);
    }
}

#[test]
fn full_bandwidth_has_no_cutoff() {
    for seed in 0..6 {
        assert_eq!(cutoff(&rounded(music(seed, RATE, LEN)), RATE), None);
    }
}

#[test]
fn a_gradual_roll_off_is_not_evidence() {
    // Six one-pole filters: 36 dB per octave from about 5 kHz on.
    let mut track = music(2, RATE, LEN);
    for channel in &mut track {
        for _ in 0..6 {
            let mut state = 0.0;
            for v in channel.iter_mut() {
                state += 0.5 * (*v - state);
                *v = state;
            }
        }
    }
    assert_eq!(cutoff(&rounded(track), RATE), None);
}

#[test]
fn an_anti_alias_filter_at_21_khz_is_not_evidence() {
    let track = rounded(low_pass(&music(3, RATE, LEN), RATE, 21_000.0));
    assert_eq!(cutoff(&track, RATE), None);
}

#[test]
fn a_wall_that_moves_is_not_evidence() {
    let track = music(5, RATE, LEN);
    let mut moving = vec![Vec::new(); 2];
    for (n, hz) in [14_000.0, 15_000.0, 16_000.0, 17_000.0, 18_000.0]
        .into_iter()
        .enumerate()
    {
        let part = low_pass(&track, RATE, hz);
        let range = n * Part::FRAMES..(n + 1) * Part::FRAMES;
        moving
            .iter_mut()
            .zip(&part)
            .for_each(|(m, p)| m.extend(&p[range.clone()]));
    }
    assert_eq!(cutoff(&rounded(moving), RATE), None);
}

#[test]
fn silence_has_no_cutoff() {
    assert_eq!(cutoff(&vec![vec![0.0; LEN]; 2], RATE), None);
}

#[test]
fn switched_bands_are_holes() {
    let track = switched(|n| n / 1152 % 5 != 0);
    let holes = holes(&track).unwrap();
    assert!((13_000..=15_000).contains(&holes.from_hz), "{holes:?}");
    assert_eq!(holes.share.parts, holes.share.of);
}

#[test]
fn music_has_no_holes() {
    for seed in 0..6 {
        assert_eq!(holes(&rounded(music(seed, RATE, LEN))), None);
    }
}

#[test]
fn a_fade_out_has_no_holes() {
    let mut track = music(6, RATE, LEN);
    for v in track.iter_mut().flat_map(|c| c.iter_mut().enumerate()) {
        *v.1 *= (-12.0 * v.0 as f32 / LEN as f32).exp();
    }
    assert_eq!(holes(&rounded(track)), None);
}

#[test]
fn a_band_that_is_always_off_is_not_a_hole() {
    assert_eq!(holes(&switched(|_| false)), None);
}

#[test]
fn audio_raised_to_twice_its_rate_has_a_wall_and_an_empty_band() {
    for rate in [44_100, 48_000] {
        let track = doubled(&music(7, rate, LEN / 2), rate);
        let wall = wall(&track, 2 * rate).unwrap();
        assert_eq!(wall.source_rate, rate);
        assert!(wall.empty_above);
        assert_eq!(wall.share.parts, wall.share.of);
    }
}

#[test]
fn true_high_resolution_has_no_wall() {
    assert_eq!(wall(&music(8, 96_000, LEN), 96_000), None);
}

#[test]
fn a_natural_roll_off_is_not_a_wall() {
    let mut track = music(9, 96_000, LEN);
    for channel in &mut track {
        for _ in 0..4 {
            let mut state = 0.0;
            for v in channel.iter_mut() {
                state += 0.6 * (*v - state);
                *v = state;
            }
        }
    }
    assert_eq!(wall(&track, 96_000), None);
}

#[test]
fn rising_ultrasonic_noise_is_not_upsampling() {
    // Audio converted from DSD: music, and noise that grows with frequency.
    let mut track = music(10, 96_000, LEN);
    let mut random = Random::new(10);
    for channel in &mut track {
        let mut last = [0.0f32; 3];
        for v in channel.iter_mut() {
            let white = 0.002 * random.gauss() as f32;
            *v += white - 3.0 * last[0] + 3.0 * last[1] - last[2];
            last = [white, last[0], last[1]];
        }
    }
    assert_eq!(wall(&track, 96_000), None);
}

#[test]
fn a_wall_with_noise_above_is_not_empty() {
    let mut random = Random::new(11);
    let mut track = doubled(&music(11, 48_000, LEN / 2), 48_000);
    for v in track.iter_mut().flatten() {
        *v += 0.0003 * random.gauss() as f32;
    }
    assert!(!wall(&track, 96_000).unwrap().empty_above);
}

#[test]
fn a_wall_below_that_of_a_lower_rate_is_not_upsampling() {
    for hz in [19_500.0, 20_300.0, 20_500.0] {
        let track = low_pass(&music(13, 48_000, LEN), 48_000, hz);
        assert_eq!(wall(&rounded(track), 48_000), None, "{hz}");
    }
}

#[test]
fn percussion_that_dies_away_has_no_holes() {
    let mut random = Random::new(14);
    for decay in [40.0, 80.0, 150.0, 300.0] {
        let hats: Vec<f32> = (0..LEN)
            .map(|n| {
                let t = (n % 5_000) as f64 / f64::from(RATE);
                (0.25 * random.gauss() * (-decay * t).exp()) as f32
            })
            .collect();
        for hz in [16_000.0, 18_000.0, 20_000.0, 20_500.0] {
            let track = rounded(low_pass(&vec![hats.clone(); 2], RATE, hz));
            assert_eq!(holes(&track), None, "decay {decay}, low-pass {hz}");
        }
    }
}

#[test]
fn a_part_says_how_loud_it_is_above_the_wall() {
    let track = doubled(&music(12, 48_000, Part::FRAMES), 48_000);
    let part = parts(&track, Part::FRAMES).remove(0);
    let wall = SpectrumDetector::new(96_000).part(&part).rate_wall();
    let Ok(PartWall::At { above_db, .. }) = wall else {
        panic!("{wall:?}");
    };
    assert!(above_db < 0.0, "{above_db}");
}

/// The noise that every DSD has above the sound: it rises with frequency.
fn with_dsd_noise(mut channels: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    for (seed, channel) in channels.iter_mut().enumerate() {
        let mut random = Random::new(seed as u64 + 9);
        let mut noise: Vec<f64> = channel.iter().map(|_| random.gauss() * 1.5e-6).collect();
        for _ in 0..6 {
            let mut last = 0.0;
            for v in &mut noise {
                (*v, last) = (*v - last, *v);
            }
        }
        for (v, noise) in channel.iter_mut().zip(noise) {
            *v += noise as f32;
        }
    }
    channels
}

fn dsd_wall(channels: Vec<Vec<f32>>) -> Option<RateWall> {
    let mut detector = SpectrumDetector::for_dsd(88_200);
    let walls: Vec<_> = parts(&with_dsd_noise(channels), Part::FRAMES)
        .iter()
        .map(|part| (part.range(), detector.part(part).rate_wall().ok()))
        .collect();
    combine_walls(&walls)
}

#[test]
fn dsd_made_from_a_lower_rate_has_its_wall_under_the_noise() {
    let channels = doubled(&music(1, 44_100, LEN / 2), 44_100);
    assert_eq!(dsd_wall(channels).map(|w| w.source_rate), Some(44_100));
}

#[test]
fn the_noise_of_dsd_hides_that_wall_from_the_usual_search() {
    let channels = doubled(&music(1, 44_100, LEN / 2), 44_100);
    assert_eq!(wall(&with_dsd_noise(channels), 88_200), None);
}

#[test]
fn dsd_with_sound_all_the_way_up_has_no_wall() {
    assert_eq!(dsd_wall(music(1, 88_200, LEN)), None);
}
