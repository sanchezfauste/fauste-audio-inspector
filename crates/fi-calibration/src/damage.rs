//! D6 to D9 on originals, and on originals with damage put in known places.

use std::fmt::Write as _;
use std::path::Path;

use fi_analysis::DamageDetector;
use fi_decode::{Decoder, Samples};
use fi_model::{Damage, Finding, Marks, is_cut_at_end};
use rayon::prelude::*;

use crate::{Set, Track};

/// Damage that is put in, every ten seconds from the fifth on.
#[derive(Debug, Clone, Copy)]
enum Put {
    /// So many milliseconds of silence.
    Dropout(u32),
    /// So many samples that stay at the value of the first.
    Stuck(u32),
    /// One sample moved by so many hundredths of full scale.
    Click(u32),
}

const PUT: [Put; 8] = [
    Put::Dropout(2),
    Put::Dropout(20),
    Put::Dropout(200),
    Put::Stuck(40),
    Put::Stuck(200),
    Put::Click(5),
    Put::Click(10),
    Put::Click(30),
];

const PLACES: u64 = 8;

impl Put {
    fn name(self) -> String {
        match self {
            Self::Dropout(ms) => format!("dropout of {ms} ms"),
            Self::Stuck(samples) => format!("{samples} stuck samples"),
            Self::Click(size) => format!("click of 0.{size:02}"),
        }
    }

    fn frames(self, rate: u32) -> u64 {
        match self {
            Self::Dropout(ms) => u64::from(rate * ms / 1000),
            Self::Stuck(samples) => u64::from(samples),
            Self::Click(_) => 1,
        }
    }

    fn found(self, damage: &Damage) -> &Marks {
        match self {
            Self::Dropout(_) => &damage.dropouts,
            Self::Stuck(_) => &damage.stuck,
            Self::Click(_) => &damage.clicks,
        }
    }
}

fn place(n: u64, rate: u32) -> u64 {
    (5 + 10 * n) * u64::from(rate)
}

/// The damage found in a file as it is, and with each kind put in.
fn measure(path: &Path) -> Result<(u32, Vec<Damage>), String> {
    let mut decoder = Decoder::open(path).map_err(|e| e.to_string())?;
    let info = decoder.info().clone();
    let rate = info.sample_rate;
    let new = || DamageDetector::new(rate, usize::from(info.channels));
    let mut detectors: Vec<DamageDetector> = (0..=PUT.len()).map(|_| new()).collect();
    let mut held = [0i32; 8];
    while let Some(block) = decoder.next_block() {
        let Samples::Int(original) = block.samples else {
            return Err("not whole numbers".to_owned());
        };
        let end = block.start + block.frames as u64;
        let is_touched = |put: Put| {
            (0..PLACES)
                .map(|n| place(n, rate))
                .any(|at| at < end && at + put.frames(rate) > block.start)
        };
        let (plain, others) = detectors.split_at_mut(1);
        for detector in plain {
            detector.add(block.start, block.samples);
        }
        for (detector, put) in others.iter_mut().zip(PUT) {
            if !is_touched(put) {
                detector.add(block.start, block.samples);
                continue;
            }
            let mut channels = original.clone();
            for n in 0..PLACES {
                let at = place(n, rate);
                let to = (at + put.frames(rate)).min(end);
                for frame in at.max(block.start)..to {
                    let here = (frame - block.start) as usize;
                    for (channel, held) in channels.iter_mut().zip(&mut held) {
                        let Some(sample) = channel.get_mut(here) else {
                            continue;
                        };
                        if frame == at && matches!(put, Put::Stuck(_)) {
                            *held = *sample;
                        }
                        *sample = match put {
                            Put::Dropout(_) => 0,
                            Put::Stuck(_) => *held,
                            Put::Click(size) => {
                                let size = (i32::MAX / 100) * size as i32;
                                // Towards zero, so that it does not clip.
                                *sample - if *sample > 0 { size } else { -size }
                            }
                        };
                    }
                }
            }
            detector.add(block.start, &Samples::Int(channels));
        }
    }
    let damage = detectors.into_iter().map(DamageDetector::finish);
    Ok((rate, damage.collect()))
}

/// Two tables: what is found in originals, and how much of the damage put in
/// them.
pub fn damage(tracks: &[Track], set: Set) -> String {
    let tracks: Vec<&Track> = tracks.iter().filter(|track| track.set() == set).collect();
    let results: Vec<(&Track, u32, Vec<Damage>)> = tracks
        .par_iter()
        .filter_map(|track| match measure(&track.path) {
            Ok((rate, damage)) => Some((*track, rate, damage)),
            Err(error) => {
                eprintln!("album {} track {}: {error}", track.album, track.number);
                None
            }
        })
        .collect();
    let mut text = String::new();
    let mut line = |written: std::fmt::Arguments| {
        let _ = writeln!(text, "{written}");
    };
    line(format_args!(
        "originals: {} of {}",
        results.len(),
        tracks.len()
    ));
    type Of = fn(&Damage) -> Finding<'_>;
    let kinds: [(&str, Of); 3] = [
        ("dropouts", Damage::dropouts),
        ("stuck", Damage::stuck),
        ("clicks", Damage::clicks),
    ];
    for (track, rate, all) in &results {
        let Some(damage) = all.first() else { continue };
        for (kind, of) in kinds {
            match of(damage) {
                Finding::None => {}
                Finding::Habit(total) => line(format_args!(
                    "   album {} track {}: {kind}, {total} (habit)",
                    track.album, track.number
                )),
                Finding::Places(marks) => {
                    let at = |range: &fi_model::FrameRange| {
                        let seconds = range.start as f64 / f64::from(*rate);
                        format!("{seconds:.3} s ({} frames)", range.end - range.start)
                    };
                    let places: Vec<String> = marks.ranges.iter().map(at).collect();
                    line(format_args!(
                        "   album {} track {}: {kind} at {}",
                        track.album,
                        track.number,
                        places.join(", ")
                    ));
                }
            }
        }
    }
    let ends = |of: fn(&Damage) -> bool| {
        let first = results.iter().filter_map(|(_, _, all)| all.first());
        first.filter(|damage| of(damage)).count()
    };
    line(format_args!(
        "start with sound: {}",
        ends(|d| d.starts_with_sound)
    ));
    line(format_args!(
        "end with sound: {}",
        ends(|d| d.ends_with_sound)
    ));
    let next = |track: &Track| {
        let is_next = |other: &&(&Track, u32, Vec<Damage>)| {
            other.0.album == track.album && other.0.number == track.number + 1
        };
        results
            .iter()
            .find(is_next)
            .and_then(|(_, _, all)| all.first())
    };
    let cut = results.iter().filter(|(track, _, all)| {
        let damage = all.first();
        damage.is_some_and(|damage| is_cut_at_end(damage, next(track)))
    });
    line(format_args!(
        "cut at the end, with the next track in view: {}",
        cut.count()
    ));
    line(format_args!(
        "damage put in, and how many more places were found:"
    ));
    for (n, put) in PUT.iter().enumerate() {
        let (mut found, mut all) = (0, 0);
        for (_, _, damage) in &results {
            let (Some(with), Some(plain)) = (damage.get(n + 1), damage.first()) else {
                continue;
            };
            let before = put.found(plain).total;
            found += u64::from(put.found(with).total.saturating_sub(before)).min(PLACES);
            all += PLACES;
        }
        let share = 100.0 * found as f64 / (all as f64).max(1.0);
        line(format_args!(
            "   {}: {found} of {all} ({share:.0} %)",
            put.name()
        ));
    }
    text
}
