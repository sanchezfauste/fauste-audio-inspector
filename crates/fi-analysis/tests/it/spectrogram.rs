use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use fi_analysis::{Spectrogram, spectrogram};
use fi_model::FrameRange;
use tempfile::{TempDir, tempdir};

use crate::support::wav;

const RATE: u32 = 44_100;
/// The width of a row.
const ROW_HZ: f32 = RATE as f32 / 1024.0;

fn file(channels: &[Vec<f32>]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    wav(&path, RATE, 24, channels);
    (dir, path)
}

fn of(channels: &[Vec<f32>], range: Option<FrameRange>) -> Spectrogram {
    let (_dir, path) = file(channels);
    let done = spectrogram(&path, range, &AtomicBool::new(false));
    done.unwrap().unwrap()
}

fn sine(row: usize, level: f32, frames: usize) -> Vec<f32> {
    let step = std::f64::consts::TAU * row as f64 / 1024.0;
    (0..frames)
        .map(|n| level * (step * n as f64).sin() as f32)
        .collect()
}

#[test]
fn a_full_scale_sine_reads_0_dbfs_in_its_row() {
    let s = of(&[sine(100, 0.999, 88_200)], None);
    let middle = s.columns() / 2;
    let level = |row| s.level(Some(0), middle, row).unwrap();
    assert!(level(100) > -0.6, "{}", level(100));
    assert!(level(110) < -80.0, "{}", level(110));
    assert_eq!(s.row_hz(100), 100.0 * ROW_HZ);
}

#[test]
fn a_click_is_seen_at_its_time() {
    // The place of the click in a frame must not matter.
    for at in [2_000_000, 2_000_111, 2_000_256, 2_000_400] {
        let mut signal = vec![0.0; 4_000_000];
        signal[at] = 0.9;
        let s = of(&[signal], None);
        let loud: Vec<usize> = (0..s.columns())
            .filter(|c| s.level(None, *c, 200).unwrap() > -62.0)
            .collect();
        assert!((1..=2).contains(&loud.len()), "{loud:?}");
        let near = |c: &usize| {
            let r = s.column_range(*c);
            r.start <= at as u64 + 512 && at as u64 <= r.end + 512
        };
        assert!(loud.iter().all(near), "{loud:?}");
    }
}

#[test]
fn a_long_signal_keeps_at_most_1024_columns() {
    for frames in [1024 * 512, 1024 * 512 + 1, 3_000_000] {
        let s = of(&[vec![0.0; frames]], None);
        assert!((512..=Spectrogram::MAX_COLUMNS).contains(&s.columns()));
        assert_eq!(s.column_range(0).start, 0);
        assert_eq!(s.column_range(s.columns() - 1).end, frames as u64);
    }
}

#[test]
fn silence_is_the_lowest_level() {
    let s = of(&[vec![0.0; 44_100]], None);
    assert_eq!(s.level(None, 3, 7), Some(Spectrogram::LOWEST));
    assert_eq!(s.level(None, s.columns(), 7), None);
    assert_eq!(s.level(None, 3, Spectrogram::ROWS), None);
    assert_eq!(s.level(Some(1), 3, 7), None);
}

#[test]
fn channels_are_apart_and_the_average_is_of_power() {
    let s = of(&[sine(100, 0.999, 44_100), vec![0.0; 44_100]], None);
    let level = |channel| s.level(channel, 20, 100).unwrap();
    assert_eq!(s.channels(), 2);
    assert!(level(Some(0)) > -0.6);
    assert_eq!(level(Some(1)), Spectrogram::LOWEST);
    assert!((level(None) + 3.0).abs() < 0.6, "{}", level(None));
}

#[test]
fn a_region_agrees_with_the_whole() {
    let mut signal = sine(100, 0.5, 600_000);
    signal.extend(sine(300, 0.5, 600_000));
    let range = FrameRange {
        start: 590_000,
        end: 610_000,
    };
    let s = of(&[signal], Some(range));
    assert_eq!(s.range, range);
    // Finer than the whole, whose columns take over a thousand frames.
    assert!(s.columns() > 100, "{}", s.columns());
    let level = |column, row| s.level(None, column, row).unwrap();
    let last = s.columns() - 1;
    assert!((level(0, 100) + 6.0).abs() < 0.6 && level(0, 300) < -80.0);
    assert!((level(last, 300) + 6.0).abs() < 0.6 && level(last, 100) < -80.0);
    let turn = (0..s.columns()).find(|c| level(*c, 300) > level(*c, 100));
    let turn = s.column_range(turn.unwrap()).start as f64;
    assert!((turn - 600_000.0).abs() < 200.0, "{turn}");
}

#[test]
fn a_range_beyond_the_end_is_cut() {
    let range = |start, end| Some(FrameRange { start, end });
    let s = of(&[vec![0.0; 10_000]], range(5_000, u64::MAX));
    assert_eq!((s.range.start, s.range.end), (5_000, 10_000));
    assert_eq!(of(&[vec![0.0; 10_000]], range(20_000, 30_000)).columns(), 0);
    assert_eq!(of(&[vec![0.0; 10_000]], range(300, 200)).columns(), 0);
}

#[test]
fn a_missing_file_is_an_error() {
    let path = std::path::Path::new("/nowhere/a.wav");
    assert!(spectrogram(path, None, &AtomicBool::new(false)).is_err());
}

#[test]
fn a_cancelled_one_is_none() {
    let (_dir, path) = file(&[vec![0.0; 44_100]]);
    let done = spectrogram(&path, None, &AtomicBool::new(true)).unwrap();
    assert!(done.is_none());
}

#[test]
fn an_empty_file_has_no_columns() {
    assert_eq!(of(&[vec![]], None).columns(), 0);
}
