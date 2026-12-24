use std::path::PathBuf;

use fi_decode::{Decoder, Samples};
use fi_model::{Checksum, DecodeFault, FrameRange, Integrity, assess};
use proptest::prelude::*;
use tempfile::{TempDir, tempdir};

use crate::support::flac::{FlacFile, Md5, flac, frame};
use crate::support::wav::{wav_f32, wav_int};
use crate::support::{decode_all, floats, ints, justified, noise};

const FRAMES: usize = 40_960;

/// Ten blocks of 4096 frames.
fn ten_blocks() -> (Vec<Vec<i32>>, FlacFile) {
    let samples = noise(7, 16, 2, FRAMES);
    let file = flac(44_100, 16, &samples, Md5::Correct);
    (samples, file)
}

fn save(name: &str, bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

fn damage_frame(file: &mut FlacFile, index: usize) {
    let at = file.frame_offsets[index] + 8000;
    file.bytes[at] ^= 0x55;
}

fn gap(start: u64, end: u64) -> DecodeFault {
    DecodeFault::Gap(FrameRange { start, end })
}

#[test]
fn a_damaged_frame_is_a_gap_at_its_position() {
    let (samples, mut file) = ten_blocks();
    damage_frame(&mut file, 4);
    let (_dir, path) = save("a.flac", &file.bytes);
    let (_, decoded, outcome) = decode_all(&path);
    assert_eq!(outcome.faults, [gap(16_384, 20_480)]);
    assert_eq!(
        assess(&outcome.checksum, &outcome.faults),
        Integrity::Damaged
    );
    // Everything around the gap is there, unchanged.
    let kept: Vec<Vec<i32>> = justified(&samples, 16)
        .iter()
        .map(|c| [&c[..16_384], &c[20_480..]].concat())
        .collect();
    assert_eq!(ints(&decoded), &kept);
    assert_eq!(outcome.decoded_frames, 36_864);
}

#[test]
fn a_damaged_first_frame_is_a_gap_from_zero() {
    let (_, mut file) = ten_blocks();
    damage_frame(&mut file, 0);
    let (_dir, path) = save("a.flac", &file.bytes);
    assert_eq!(decode_all(&path).2.faults, [gap(0, 4096)]);
}

#[test]
fn a_damaged_last_frame_is_a_truncation() {
    let (_, mut file) = ten_blocks();
    damage_frame(&mut file, 9);
    let (_dir, path) = save("a.flac", &file.bytes);
    assert_eq!(
        decode_all(&path).2.faults,
        [DecodeFault::Truncated {
            expected: 40_960,
            decoded: 36_864
        }]
    );
}

#[test]
fn a_truncated_file_reports_what_is_missing() {
    let (_, file) = ten_blocks();
    let cut = file.frame_offsets[6] + 8000;
    let (_dir, path) = save("a.flac", &file.bytes[..cut]);
    let outcome = decode_all(&path).2;
    assert_eq!(outcome.decoded_frames, 24_576);
    assert_eq!(
        outcome.faults,
        [DecodeFault::Truncated {
            expected: 40_960,
            decoded: 24_576
        }]
    );
    assert_ne!(outcome.checksum, Checksum::Match);
}

#[test]
fn a_truncated_wav_reports_what_is_missing() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    wav_int(&path, 44_100, 16, &noise(3, 16, 2, 10_000));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, &bytes[..44 + 6_000 * 4]).unwrap();
    let outcome = decode_all(&path).2;
    let [DecodeFault::Truncated { expected, decoded }] = outcome.faults[..] else {
        panic!("{:?}", outcome.faults);
    };
    assert_eq!(expected, 10_000);
    assert_eq!(decoded, outcome.decoded_frames);
    // Audio is read in packets: the one the cut falls in is lost.
    assert!((4_800..=6_000).contains(&decoded), "{decoded}");
}

#[test]
fn non_finite_samples_are_reported_and_kept() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    wav_f32(&path, 48_000, &[vec![0.0, f32::NAN, 0.5, f32::INFINITY]]);
    let (_, samples, outcome) = decode_all(&path);
    assert_eq!(
        outcome.faults,
        [DecodeFault::NonFinite {
            first_at: 1,
            count: 2
        }]
    );
    let kept = &floats(&samples)[0];
    assert!(kept[1].is_nan());
    assert_eq!((kept[0], kept[2], kept[3]), (0.0, 0.5, f32::INFINITY));
}

#[test]
fn a_change_of_channels_mid_stream_is_a_corrupt_packet() {
    let (_, file) = ten_blocks();
    let mono = noise(9, 16, 1, 4096);
    let mut bytes = file.bytes[..file.frame_offsets[4]].to_vec();
    bytes.extend(frame(4, 16, &[&mono[0]]));
    bytes.extend(&file.bytes[file.frame_offsets[5]..]);
    let (_dir, path) = save("a.flac", &bytes);
    let (_, samples, outcome) = decode_all(&path);
    assert_eq!(samples.channels(), 2);
    assert!(
        outcome.faults == [DecodeFault::CorruptPacket { at: 16_384 }]
            || outcome.faults == [gap(16_384, 20_480)],
        "{:?}",
        outcome.faults
    );
    assert_eq!(outcome.decoded_frames, 36_864);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn random_damage_never_panics(
        hits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..20),
        in_header in any::<bool>(),
    ) {
        let samples = noise(5, 16, 2, 3 * 4096);
        let mut bytes = flac(44_100, 16, &samples, Md5::Correct).bytes;
        let reach = if in_header { 64 } else { bytes.len() };
        for (at, value) in &hits {
            bytes[at.index(reach)] = *value;
        }
        let (_dir, path) = save("a.flac", &bytes);
        if let Ok(mut decoder) = Decoder::open(&path) {
            let mut decoded: Vec<Vec<i32>> = vec![Vec::new(); samples.len()];
            while let Some(block) = decoder.next_block() {
                if let Samples::Int(channels) = block.samples {
                    decoded.iter_mut().zip(channels).for_each(|(a, c)| a.extend(c));
                }
            }
            let outcome = decoder.finish();
            if decoded != justified(&samples, 16) {
                prop_assert_ne!(assess(&outcome.checksum, &outcome.faults), Integrity::Intact);
            }
        }
    }
}
