use std::path::PathBuf;

use fi_decode::Decoder;
use fi_model::{Checksum, Codec, Integrity, SampleFormat, assess};
use proptest::prelude::*;
use tempfile::{TempDir, tempdir};

use crate::support::flac::{Md5, flac};
use crate::support::{decode_all, fixture, ints, justified, noise};

fn write(bits: u8, samples: &[Vec<i32>], md5: Md5) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.flac");
    std::fs::write(&path, flac(44_100, bits, samples, md5).bytes).unwrap();
    (dir, path)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]
    #[test]
    fn written_samples_come_back_exact(seed in any::<u64>(), deep in any::<bool>()) {
        let bits = if deep { 24 } else { 16 };
        let samples = noise(seed, bits, 2, 3 * 4096 - 100);
        let (_dir, path) = write(bits, &samples, Md5::Correct);
        let (info, decoded, outcome) = decode_all(&path);
        prop_assert_eq!(info.codec, Codec::Flac);
        prop_assert_eq!(info.format, Some(SampleFormat::Int { bits }));
        prop_assert_eq!(ints(&decoded), &justified(&samples, u32::from(bits)));
        prop_assert_eq!(outcome.checksum, Checksum::Match);
    }
}

#[test]
fn a_correct_md5_matches() {
    let (_dir, path) = write(16, &noise(1, 16, 2, 8192), Md5::Correct);
    let (_, _, outcome) = decode_all(&path);
    assert_eq!(outcome.checksum, Checksum::Match);
    assert_eq!(outcome.faults, []);
    assert_eq!(
        assess(&outcome.checksum, &outcome.faults),
        Integrity::Intact
    );
}

#[test]
fn a_wrong_md5_is_a_mismatch() {
    let (_dir, path) = write(16, &noise(1, 16, 2, 8192), Md5::Wrong);
    let (_, _, outcome) = decode_all(&path);
    assert_eq!(outcome.checksum, Checksum::Mismatch);
    assert_eq!(outcome.faults, []);
    assert_eq!(
        assess(&outcome.checksum, &outcome.faults),
        Integrity::Damaged
    );
}

#[test]
fn a_missing_md5_is_absent() {
    let (_dir, path) = write(16, &noise(1, 16, 2, 8192), Md5::Zero);
    let (_, _, outcome) = decode_all(&path);
    assert_eq!(outcome.checksum, Checksum::Absent);
    assert_eq!(
        assess(&outcome.checksum, &outcome.faults),
        Integrity::CannotBeVerified
    );
}

#[test]
fn reference_encoder_files_are_intact() {
    for (name, bits) in [("tone16.flac", 16), ("tone24.flac", 24)] {
        let (info, _, outcome) = decode_all(&fixture(name));
        assert_eq!(info.format, Some(SampleFormat::Int { bits }), "{name}");
        assert_eq!(outcome.checksum, Checksum::Match, "{name}");
        assert_eq!(outcome.decoded_frames, 22_050, "{name}");
    }
}

#[test]
fn stopping_early_is_not_a_verification() {
    let (_dir, path) = write(16, &noise(1, 16, 2, 8192), Md5::Correct);
    let mut decoder = Decoder::open(&path).unwrap();
    assert!(decoder.next_block().is_some());
    assert_eq!(decoder.finish().checksum, Checksum::Absent);
}
