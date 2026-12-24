use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use fi_decode::{Decoder, FileCheck, OpenError, Variant, check_file};
use fi_model::{Codec, DecodeFault, FrameRange, Integrity, SampleFormat};
use tempfile::{TempDir, tempdir};
use wavicle::{EncodeParams, encode_float, encode_int};

use crate::support::{decode_all, floats, ints, justified, noise};

const RATE: u32 = 44_100;
/// The start of every block.
const MAGIC: &[u8] = b"wvpk";

fn interleaved<T: Copy>(channels: &[Vec<T>]) -> Vec<T> {
    (0..channels[0].len())
        .flat_map(|i| channels.iter().map(move |c| c[i]))
        .collect()
}

fn encoded(bits: u8, channels: &[Vec<i32>]) -> Vec<u8> {
    let params = EncodeParams {
        channels: channels.len() as u32,
        sample_rate: RATE,
        bits_per_sample: u32::from(bits),
    };
    encode_int(params, &interleaved(channels)).unwrap()
}

fn saved(bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wv");
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

fn check(bytes: &[u8]) -> FileCheck {
    let (_dir, path) = saved(bytes);
    check_file(&path, &AtomicBool::new(false)).unwrap().unwrap()
}

/// Where each block starts, and the frames in each.
fn blocks(bytes: &[u8]) -> Vec<(usize, u64)> {
    let mut at = 0;
    let mut found = Vec::new();
    while bytes.get(at..at + 4) == Some(MAGIC) {
        let word = |i: usize| u32::from_le_bytes(bytes[at + i..at + i + 4].try_into().unwrap());
        found.push((at, u64::from(word(20))));
        at += word(4) as usize + 8;
    }
    found
}

#[test]
fn integer_samples_are_exact_at_every_depth() {
    for (bits, channels) in [(16, 2), (16, 1), (24, 2), (32, 2)] {
        let audio = noise(7, bits, channels, 100_000);
        let (_dir, path) = saved(&encoded(bits, &audio));
        let (info, samples, outcome) = decode_all(&path);
        assert_eq!(info.codec, Codec::WavPack);
        assert_eq!(info.codec.is_lossless(), Some(true));
        assert_eq!(info.sample_rate, RATE);
        assert_eq!(usize::from(info.channels), channels);
        assert_eq!(info.format, Some(SampleFormat::Int { bits }));
        assert_eq!(info.declared_frames, Some(100_000));
        assert_eq!(outcome.faults, []);
        assert!(*ints(&samples) == justified(&audio, u32::from(bits)));
    }
}

#[test]
fn float_samples_are_exact() {
    let audio: Vec<Vec<f32>> = (1..3)
        .map(|k| {
            (0..30_000)
                .map(|i| (i as f32 * 0.01 * k as f32).sin() * 0.7)
                .collect()
        })
        .collect();
    let (_dir, path) = saved(&encode_float(2, RATE, &interleaved(&audio)).unwrap());
    let (info, samples, _) = decode_all(&path);
    assert_eq!(info.format, Some(SampleFormat::Float));
    assert!(*floats(&samples) == audio);
}

#[test]
fn all_the_sums_right_is_intact() {
    let checked = check(&encoded(16, &noise(3, 16, 2, 200_000)));
    assert_eq!(checked.integrity, Integrity::Intact);
}

#[test]
fn a_length_that_is_not_stated_cannot_be_verified() {
    let mut bytes = encoded(16, &noise(3, 16, 2, 200_000));
    for (at, _) in blocks(&bytes) {
        bytes[at + 12..at + 16].fill(0xFF);
    }
    let checked = check(&bytes);
    assert_eq!(checked.info.declared_frames, None);
    assert_eq!(checked.outcome.faults, []);
    assert_eq!(checked.integrity, Integrity::CannotBeVerified);
}

#[test]
fn a_damaged_block_is_a_gap_where_it_is() {
    let good = encoded(16, &noise(3, 16, 2, 400_000));
    let blocks = blocks(&good);
    assert!(blocks.len() > 3, "{blocks:?}");
    let start = blocks[0].1;
    let gap = DecodeFault::Gap(FrameRange {
        start,
        end: start + blocks[1].1,
    });
    // In its audio, and in its header.
    for offset in [600, 0, 5] {
        let mut bytes = good.clone();
        bytes[blocks[1].0 + offset] ^= 0x55;
        let checked = check(&bytes);
        assert_eq!(
            checked.outcome.faults,
            std::slice::from_ref(&gap),
            "byte {offset}"
        );
        assert_eq!(checked.outcome.decoded_frames, 400_000 - blocks[1].1);
        assert_eq!(checked.integrity, Integrity::Damaged);
    }
}

#[test]
fn a_cut_file_is_truncated() {
    let good = encoded(16, &noise(3, 16, 2, 400_000));
    let blocks = blocks(&good);
    let checked = check(&good[..blocks[2].0 + 1000]);
    let decoded = blocks[0].1 + blocks[1].1;
    let expected = 400_000;
    assert_eq!(
        checked.outcome.faults,
        [DecodeFault::Truncated { expected, decoded }]
    );
}

#[test]
fn audio_that_repeats_is_reported() {
    let good = encoded(16, &noise(3, 16, 2, 400_000));
    let blocks = blocks(&good);
    let (second, third) = (blocks[1].0, blocks[2].0);
    let repeated = [&good[..third], &good[second..]].concat();
    let at = blocks[0].1 + blocks[1].1;
    let checked = check(&repeated);
    assert_eq!(checked.outcome.faults, [DecodeFault::CorruptPacket { at }]);
    assert_eq!(checked.outcome.decoded_frames, 400_000);
}

#[test]
fn a_tag_around_the_audio_is_not_damage() {
    let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x05hello".to_vec();
    bytes.extend(encoded(16, &noise(3, 16, 2, 50_000)));
    bytes.extend(b"APETAGEX");
    bytes.extend([0x20; 300]);
    assert_eq!(check(&bytes).integrity, Integrity::Intact);
}

#[test]
fn what_is_not_supported_is_named() {
    let good = encoded(16, &noise(3, 16, 2, 50_000));
    // Hybrid is bit 3 of the flags; more channels, a block that is not the last of its group.
    for (byte, change, variant) in [
        (24, 0x08, Variant::HybridWavPack),
        (25, 0x10, Variant::MultichannelWavPack),
    ] {
        let mut bytes = good.clone();
        bytes[byte] ^= change;
        let (_dir, path) = saved(&bytes);
        let error = Decoder::open(&path).err();
        assert!(
            matches!(&error, Some(OpenError::Variant(v)) if *v == variant),
            "{error:?}"
        );
    }
}

/// Changes a number of four bytes.
fn field(bytes: &mut [u8], at: usize, change: impl Fn(u32) -> u32) {
    let word = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    bytes[at..at + 4].copy_from_slice(&change(word).to_le_bytes());
}

#[test]
fn a_size_past_the_end_hides_only_its_block() {
    let mut bytes = encoded(16, &noise(3, 16, 2, 400_000));
    let blocks = blocks(&bytes);
    // The last but one: the file ends before the size does.
    let n = blocks.len() - 2;
    field(&mut bytes, blocks[n].0 + 4, |size| size + 0x80000);
    let checked = check(&bytes);
    let start = blocks[..n].iter().map(|(_, frames)| frames).sum();
    let end = start + blocks[n].1;
    let gap = DecodeFault::Gap(FrameRange { start, end });
    assert_eq!(checked.outcome.faults, [gap]);
    assert_eq!(checked.outcome.decoded_frames, 400_000 - blocks[n].1);
}

#[test]
fn a_wrong_place_loses_no_audio() {
    let good = encoded(16, &noise(3, 16, 2, 400_000));
    let blocks = blocks(&good);
    let last = blocks.len() - 1;
    for (n, change) in [(1, 90_000), (last, 90_000), (2, -50_000), (last, -50_000)] {
        let mut bytes = good.clone();
        field(&mut bytes, blocks[n].0 + 16, |i| {
            i.wrapping_add_signed(change)
        });
        let checked = check(&bytes);
        let at = blocks[..n].iter().map(|(_, frames)| frames).sum();
        assert_eq!(
            checked.outcome.faults,
            [DecodeFault::CorruptPacket { at }],
            "block {n} by {change}"
        );
        assert_eq!(checked.outcome.decoded_frames, 400_000);
    }
}

#[test]
fn a_block_that_is_not_there_is_a_gap() {
    let good = encoded(16, &noise(3, 16, 2, 400_000));
    let blocks = blocks(&good);
    let bytes = [&good[..blocks[1].0], &good[blocks[2].0..]].concat();
    let start = blocks[0].1;
    let end = start + blocks[1].1;
    let gap = DecodeFault::Gap(FrameRange { start, end });
    assert_eq!(check(&bytes).outcome.faults, [gap]);
}

#[test]
fn damage_in_the_first_header_is_not_taken_for_the_format() {
    let good = encoded(16, &noise(3, 16, 2, 400_000));
    let blocks = blocks(&good);
    let end = blocks[0].1;
    // The bit of mono, and one of the sample rate.
    for (byte, bit) in [(24, 0x04), (26, 0x80)] {
        let mut bytes = good.clone();
        bytes[byte] ^= bit;
        let checked = check(&bytes);
        assert_eq!((checked.info.channels, checked.info.sample_rate), (2, RATE));
        let gap = DecodeFault::Gap(FrameRange { start: 0, end });
        assert_eq!(checked.outcome.faults, [gap], "byte {byte}");
    }
}

#[test]
fn another_file_after_the_tag_is_not_passed_over() {
    let one = encoded(16, &noise(3, 16, 2, 50_000));
    let joined = [one.as_slice(), b"APETAGEX and more", &one].concat();
    let checked = check(&joined);
    let at = 50_000;
    assert_eq!(checked.outcome.faults, [DecodeFault::CorruptPacket { at }]);
    assert_eq!(checked.integrity, Integrity::Damaged);
}
