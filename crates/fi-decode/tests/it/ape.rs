use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use fi_decode::{Decoder, FileCheck, OpenError, Variant, check_file};
use fi_model::{Codec, DecodeFault, Integrity, SampleFormat};
use tempfile::{TempDir, tempdir};

use crate::support::{decode_all, fixture, ints};

const SEVERAL: &str = "ape/multiframe_16s_c2000.ape";

fn check(path: &Path) -> FileCheck {
    check_file(path, &AtomicBool::new(false)).unwrap().unwrap()
}

fn changed(change: impl Fn(&mut Vec<u8>)) -> (TempDir, PathBuf) {
    let mut bytes = std::fs::read(fixture(SEVERAL)).unwrap();
    change(&mut bytes);
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.ape");
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

/// FNV-1a of the samples, interleaved, as 32-bit words.
fn hash(channels: &[Vec<i32>]) -> u64 {
    (0..channels[0].len())
        .flat_map(|i| channels.iter().flat_map(move |c| c[i].to_le_bytes()))
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

#[test]
fn samples_are_those_of_another_decoder() {
    for (name, bits, expected) in [
        (SEVERAL, 16, 0xd2a1_f362_e6f5_0c55),
        ("ape/sine_24s_c2000.ape", 24, 0xeecc_6211_5aa9_4195),
    ] {
        let (info, samples, outcome) = decode_all(&fixture(name));
        assert_eq!(info.codec, Codec::MonkeysAudio);
        assert_eq!(info.codec.is_lossless(), Some(true));
        assert_eq!(info.format, Some(SampleFormat::Int { bits }));
        assert_eq!(info.declared_frames, Some(outcome.decoded_frames));
        assert_eq!(hash(ints(&samples)), expected, "{name}");
        assert_eq!(check(&fixture(name)).integrity, Integrity::Intact);
    }
}

#[test]
fn a_damaged_frame_is_a_gap_where_it_is() {
    // The first frame is the first of two.
    let (_dir, path) = changed(|bytes| bytes[20_000] ^= 0xFF);
    let checked = check(&path);
    let [DecodeFault::Gap(gap)] = checked.outcome.faults.as_slice() else {
        panic!("{:?}", checked.outcome.faults);
    };
    assert_eq!(gap.start, 0);
    let declared = checked.info.declared_frames.unwrap();
    assert!(gap.end < declared);
    assert_eq!(checked.outcome.decoded_frames, declared - gap.end);
}

#[test]
fn a_cut_file_is_truncated() {
    let len = std::fs::metadata(fixture(SEVERAL)).unwrap().len() as usize;
    // Inside the last frame, and inside the first.
    for keep in [len - 5000, 20_000] {
        let (_dir, path) = changed(|bytes| bytes.truncate(keep));
        let checked = check(&path);
        let expected = checked.info.declared_frames.unwrap();
        let decoded = checked.outcome.decoded_frames;
        assert!(decoded < expected);
        assert_eq!(
            checked.outcome.faults,
            [DecodeFault::Truncated { expected, decoded }],
            "{keep}"
        );
    }
}

#[test]
fn a_header_that_lies_is_refused() {
    // The number of frames, far more than the file can hold.
    let (_dir, path) = changed(|bytes| bytes[52 + 12..52 + 16].fill(0xFF));
    assert!(Decoder::open(&path).is_err());
}

#[test]
fn floats_are_refused_by_name() {
    // Bit 12 of the flags. Nobody could check such a file against another decoder.
    let (_dir, path) = changed(|bytes| bytes[52 + 3] |= 0x10);
    let error = Decoder::open(&path).err();
    assert!(
        matches!(error, Some(OpenError::Variant(Variant::FloatMonkeysAudio))),
        "{error:?}"
    );
}

#[test]
fn zeros_after_a_tag_are_passed_over() {
    let (_dir, path) = changed(|bytes| {
        let mut all = b"ID3\x04\x00\x00\x00\x00\x00\x05hello".to_vec();
        all.extend([0; 50]);
        all.append(bytes);
        *bytes = all;
    });
    let checked = check(&path);
    assert_eq!(checked.info.codec, Codec::MonkeysAudio);
    assert_eq!(checked.integrity, Integrity::Intact);
}
