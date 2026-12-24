use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use fi_analysis::{Limit, Report, analyze};
use fi_model::{CodecFamily, Headline, Integrity, Level, Reason};
use tempfile::{TempDir, tempdir};

use crate::support::{RATE, coded, doubled, music, wav};

const SECONDS: usize = RATE as usize;

fn saved(rate: u32, bits: u16, channels: &[Vec<f32>]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    wav(&path, rate, bits, channels);
    (dir, path)
}

fn report(path: &Path) -> Report {
    analyze(path, &AtomicBool::new(false)).unwrap().unwrap()
}

fn report_of(rate: u32, bits: u16, channels: &[Vec<f32>]) -> Report {
    let (_dir, path) = saved(rate, bits, channels);
    report(&path)
}

#[test]
fn a_clean_file_has_no_indications_and_says_its_limits() {
    let report = report_of(RATE, 16, &music(1, RATE, 12 * SECONDS));
    assert_eq!(report.lossy_origin, Level::NoIndications);
    assert_eq!(report.upsampled, Level::NotAssessed(Reason::RateTooLow));
    assert_eq!(report.headline, Headline::NoIndications);
    assert_eq!(report.integrity, Integrity::CannotBeVerified);
    for limit in [
        Limit::HighBitrateLossy,
        Limit::ResampledLossy,
        Limit::NotCoveredCodecs,
    ] {
        assert!(report.limits.contains(&limit), "V10: {limit:?}");
    }
}

#[test]
fn v6_a_coded_file_is_suspicious_with_its_ranges() {
    let track = coded(&music(2, RATE, 12 * SECONDS), 1.5);
    let report = report_of(RATE, 16, &track);
    let framing = report.lossy.framing.as_ref().unwrap();
    assert_eq!(framing.family, CodecFamily::Aac);
    assert_eq!(framing.ranges.len(), framing.share.parts as usize);
    // Not calibrated yet (V9).
    assert_eq!(report.lossy_origin, Level::Suspicious);
    assert_eq!(report.headline, Headline::Suspicious);
}

#[test]
fn v6_a_track_coded_in_its_second_half_says_which_part() {
    let clean = music(3, RATE, 24 * SECONDS);
    let coded = coded(&clean, 1.5);
    let half = 12 * SECONDS;
    let joined: Vec<Vec<f32>> = clean
        .iter()
        .zip(&coded)
        .map(|(a, b)| [&a[..half], &b[half..]].concat())
        .collect();
    let framing = report_of(RATE, 16, &joined).lossy.framing.unwrap();
    assert!(framing.share.parts < framing.share.of);
    assert!(framing.ranges.iter().all(|r| r.end > half as u64));
}

#[test]
fn v7_a_lossy_file_is_not_assessed() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/synthetic.mp3");
    let report = report(&path);
    assert_eq!(report.lossy_origin, Level::NotAssessed(Reason::LossyFormat));
    assert_eq!(report.bits, None);
}

#[test]
fn v8_a_short_or_silent_track_is_not_assessed() {
    let short = report_of(RATE, 16, &music(4, RATE, 2 * SECONDS));
    assert_eq!(short.lossy_origin, Level::NotAssessed(Reason::TooShort));
    assert_eq!(short.headline, Headline::NotAssessed);
    let silent = report_of(96_000, 24, &vec![vec![0.0; 960_000]; 2]);
    assert_eq!(silent.lossy_origin, Level::NotAssessed(Reason::TooQuiet));
    assert_eq!(silent.upsampled, Level::NotAssessed(Reason::TooQuiet));
    assert_eq!(silent.bits, None);
}

#[test]
fn v5_a_damaged_file_is_still_assessed() {
    let (_dir, path) = saved(RATE, 16, &music(5, RATE, 12 * SECONDS));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, &bytes[..bytes.len() * 3 / 4]).unwrap();
    let report = report(&path);
    assert_eq!(report.integrity, Integrity::Damaged);
    assert_eq!(report.lossy_origin, Level::NoIndications);
    assert_eq!(report.headline, Headline::Damaged);
}

#[test]
fn an_upsampled_file_is_noticed() {
    let track = doubled(&music(6, RATE, 8 * SECONDS), RATE);
    let report = report_of(2 * RATE, 24, &track);
    assert_eq!(report.wall.as_ref().unwrap().source_rate, RATE);
    assert_eq!(report.upsampled, Level::Suspicious);
    assert_eq!(report.bits.unwrap().used, 24);
    assert!(report.limits.contains(&Limit::HiddenPadding));
    assert!(report.limits.contains(&Limit::RateNotCovered));
}

#[test]
fn padded_audio_is_noticed() {
    let track = crate::support::rounded(music(7, RATE, 8 * SECONDS));
    let report = report_of(RATE, 24, &track);
    assert_eq!(report.bits.unwrap().used, 16);
    assert_eq!(report.headline, Headline::Suspicious);
}

#[test]
fn an_unknown_length_is_analysed() {
    let (_dir, path) = saved(RATE, 16, &coded(&music(8, RATE, 24 * SECONDS), 1.5));
    let mut bytes = std::fs::read(&path).unwrap();
    // The lengths of the file and of the audio, as a pipe leaves them.
    bytes[4..8].fill(0xff);
    bytes[40..44].fill(0xff);
    std::fs::write(&path, bytes).unwrap();
    let report = report(&path);
    assert_eq!(report.info.declared_frames, None);
    assert!(report.lossy.framing.is_some());
}

#[test]
fn a_cancelled_analysis_returns_none() {
    let (_dir, path) = saved(RATE, 16, &music(9, RATE, SECONDS));
    assert!(analyze(&path, &AtomicBool::new(true)).unwrap().is_none());
}

#[test]
fn the_report_keeps_what_each_part_showed() {
    let track = coded(&music(10, RATE, 12 * SECONDS), 1.5);
    let report = report_of(RATE, 16, &track);
    let share = report.lossy.framing.unwrap().share;
    assert!(report.parts.is_sorted_by_key(|p| p.range.start));
    let assessed = report.parts.iter().filter_map(|p| p.framing);
    assert_eq!(assessed.count(), share.of as usize);
    assert!(report.parts.iter().any(|p| p.cutoff.is_some()));
}
