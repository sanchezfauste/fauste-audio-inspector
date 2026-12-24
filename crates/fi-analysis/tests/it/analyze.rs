use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use fi_analysis::{Limit, Report, analyze};
use fi_model::{CodecFamily, Headline, Integrity, Level, Reason};
use tempfile::{TempDir, tempdir};

use crate::support::{RATE, coded, doubled, low_pass, music, wav};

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
    assert!(report.limits.contains(&Limit::FramingNotCovered));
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
    let assessed = report.parts.iter().filter_map(|p| p.framing.ok());
    assert_eq!(assessed.count(), share.of as usize);
    assert!(report.parts.iter().any(|p| p.cutoff.is_ok()));
}

#[test]
fn v8_a_finding_in_a_short_track_is_evidence_without_a_level() {
    let short = report_of(RATE, 16, &coded(&music(11, RATE, 3 * SECONDS), 1.5));
    assert!(short.lossy.framing.is_some());
    assert_eq!(short.lossy_origin, Level::NotAssessed(Reason::TooShort));
}

fn squares(rate: u32, seconds: usize) -> Vec<Vec<f32>> {
    let wave = |n: usize| if n % 3072 < 1536 { 0.4 } else { -0.4 };
    vec![(0..rate as usize * seconds).map(wave).collect(); 2]
}

#[test]
fn v8_the_reason_given_is_the_true_one() {
    let reason = |rate, channels: &[Vec<f32>]| match report_of(rate, 16, channels).lossy_origin {
        Level::NotAssessed(reason) => reason,
        level => panic!("{level:?}"),
    };
    let low = music(12, 11_025, 11_025 * 10);
    assert_eq!(reason(11_025, &low), Reason::RateNotCovered);
    let dull = low_pass(&music(13, RATE, 10 * SECONDS), RATE, 4_000.0);
    assert_eq!(reason(RATE, &dull), Reason::NoHighSound);
    assert_eq!(reason(RATE, &squares(RATE, 10)), Reason::Repeating);
}

#[test]
fn regular_signals_are_never_a_finding() {
    for rate in [44_100, 48_000] {
        let report = report_of(rate, 16, &squares(rate, 30));
        assert_eq!(report.lossy.framing, None, "{rate}");
    }
}

#[test]
fn an_unknown_length_is_assessed_from_5_seconds_on() {
    for seconds in [6, 60] {
        let (_dir, path) = saved(RATE, 16, &music(14, RATE, seconds * SECONDS));
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[4..8].fill(0xff);
        bytes[40..44].fill(0xff);
        std::fs::write(&path, bytes).unwrap();
        let report = report(&path);
        assert_eq!(report.info.declared_frames, None);
        assert_eq!(report.lossy_origin, Level::NoIndications, "{seconds} s");
        assert!((6..=16).contains(&report.parts.len()), "{seconds} s");
        let starts: Vec<u64> = report.parts.iter().map(|p| p.range.start).collect();
        let step = starts[1] - starts[0];
        assert!(starts.windows(2).all(|w| w[1] - w[0] == step), "{starts:?}");
    }
}

#[test]
fn v10_no_upsampling_found_says_what_it_can_miss() {
    let report = report_of(96_000, 24, &music(15, 96_000, 96_000 * 10));
    assert_eq!(report.upsampled, Level::NoIndications);
    assert!(report.limits.contains(&Limit::GentleUpsampling));
}

#[test]
fn a_mostly_silent_track_says_how_little_was_assessed() {
    let mut track = music(16, RATE, 60 * SECONDS);
    for channel in &mut track {
        channel[32 * SECONDS..].fill(0.0);
    }
    let framing = report_of(RATE, 16, &track).coverage.framing;
    assert!(framing.parts < framing.of, "{framing:?}");
}

#[test]
fn only_cd_audio_has_sums() {
    let second = music(20, RATE, SECONDS);
    let sums = report_of(RATE, 16, &second).sums.unwrap();
    assert_eq!(sums.frames, SECONDS as u64);
    assert_eq!(report_of(RATE, 24, &second).sums, None);
    assert_eq!(report_of(48_000, 16, &second).sums, None);
    assert_eq!(report_of(RATE, 16, &second[..1]).sums, None);
}

#[test]
fn sums_are_those_of_the_samples_in_the_file() {
    let (_dir, path) = saved(RATE, 16, &music(21, RATE, SECONDS));
    let sums = report(&path).sums.unwrap();
    let file = std::fs::read(&path).unwrap();
    let data = &file[file.len() - SECONDS * 4..];
    let mut crc = fi_dsp::Crc32::default();
    crc.update(data);
    assert_eq!(sums.crc, crc.value());
}

#[test]
fn a_file_with_faults_has_no_sums() {
    let (_dir, path) = saved(RATE, 16, &music(22, RATE, SECONDS));
    let file = std::fs::read(&path).unwrap();
    std::fs::write(&path, &file[..file.len() / 2]).unwrap();
    let report = report(&path);
    assert!(!report.outcome.faults.is_empty());
    assert_eq!(report.sums, None);
}
