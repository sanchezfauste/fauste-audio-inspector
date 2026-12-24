use std::f64::consts::TAU;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use fi_decode::{Decoder, FileCheck, OpenError, Variant, check_file};
use fi_model::{Codec, DecodeFault, Integrity};
use tempfile::{TempDir, tempdir};

use crate::support::dsd::{dff, dsf, modulated};
use crate::support::{decode_all, floats};

const DSD64: u32 = 2_822_400;

fn saved(bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.dsf");
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

fn check(bytes: &[u8]) -> FileCheck {
    let (_dir, path) = saved(bytes);
    check_file(&path, &AtomicBool::new(false)).unwrap().unwrap()
}

fn tone(rate: u32, seconds: f64, hz: f64, level: f64) -> Vec<u8> {
    let samples = (f64::from(rate) * seconds) as usize;
    modulated(samples, |i| {
        level * (TAU * hz * i as f64 / f64::from(rate)).sin()
    })
}

fn amplitude(samples: &[f32], rate: u32, hz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in samples.iter().enumerate() {
        let phase = TAU * hz * i as f64 / f64::from(rate);
        re += f64::from(*v) * phase.cos();
        im += f64::from(*v) * phase.sin();
    }
    2.0 * re.hypot(im) / samples.len() as f64
}

#[test]
fn a_tone_comes_out_at_its_level_from_every_rate() {
    for (dsd, rate) in [
        (DSD64, 88_200),
        (2 * DSD64, 88_200),
        (4 * DSD64, 88_200),
        (8 * DSD64, 88_200),
        (3_072_000, 96_000),
    ] {
        let channels = [tone(dsd, 0.1, 1000.0, 0.5), tone(dsd, 0.1, 5000.0, 0.25)];
        for bytes in [dsf(dsd, &channels), dff(dsd, &channels, b"DSD ")] {
            let (_dir, path) = saved(&bytes);
            let (info, samples, outcome) = decode_all(&path);
            assert_eq!(info.codec, Codec::Dsd { rate: dsd });
            assert_eq!(info.codec.is_lossless(), Some(true));
            assert_eq!((info.sample_rate, info.channels), (rate, 2));
            assert_eq!(info.format, None);
            assert_eq!(outcome.faults, []);
            assert_eq!(info.declared_frames, Some(outcome.decoded_frames));
            // Whole periods of both, after the filter has settled.
            let middle = |c: usize| &floats(&samples)[c][882..882 + rate as usize / 20];
            let (left, right) = (middle(0), middle(1));
            let found = amplitude(left, rate, 1000.0);
            assert!((found - 0.5).abs() < 0.005, "{dsd}: {found}");
            let found = amplitude(right, rate, 5000.0);
            assert!((found - 0.25).abs() < 0.005, "{dsd}: {found}");
        }
    }
}

#[test]
fn a_healthy_file_cannot_be_verified() {
    let checked = check(&dsf(DSD64, &[tone(DSD64, 0.1, 1000.0, 0.5)]));
    assert_eq!(checked.integrity, Integrity::CannotBeVerified);
}

#[test]
fn the_padding_of_the_last_block_is_not_audio() {
    let audio = tone(DSD64, 0.02, 1000.0, 0.5);
    assert!(!audio.len().is_multiple_of(4096));
    let checked = check(&dsf(DSD64, &[audio.clone(), audio.clone()]));
    assert_eq!(checked.outcome.decoded_frames, audio.len() as u64 / 4);
}

#[test]
fn a_cut_file_is_truncated() {
    let audio = tone(DSD64, 0.1, 1000.0, 0.5);
    let channels = [audio.clone(), audio.clone()];
    for good in [dsf(DSD64, &channels), dff(DSD64, &channels, b"DSD ")] {
        let checked = check(&good[..good.len() / 2]);
        let [DecodeFault::Truncated { expected, decoded }] = checked.outcome.faults[..] else {
            panic!("{:?}", checked.outcome.faults);
        };
        assert_eq!(expected, audio.len() as u64 / 4);
        assert!(decoded > expected / 3 && decoded < expected * 2 / 3);
    }
}

#[test]
fn six_channels_are_kept() {
    let audio = tone(DSD64, 0.05, 1000.0, 0.5);
    let checked = check(&dff(DSD64, &vec![audio; 6], b"DSD "));
    assert_eq!(checked.info.channels, 6);
    assert_eq!(checked.outcome.faults, []);
}

#[test]
fn compressed_dsd_is_named() {
    let audio = tone(DSD64, 0.05, 1000.0, 0.5);
    let (_dir, path) = saved(&dff(DSD64, &[audio], b"DST "));
    let error = Decoder::open(&path).err();
    assert!(
        matches!(error, Some(OpenError::Variant(Variant::CompressedDsd))),
        "{error:?}"
    );
}

#[test]
fn a_header_that_lies_is_refused() {
    let good = dsf(DSD64, &[tone(DSD64, 0.05, 1000.0, 0.5)]);
    // The channels, the rate and the size of a block.
    for at in [52, 56, 72] {
        for value in [0, u32::MAX] {
            let mut bytes = good.clone();
            bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
            let (_dir, path) = saved(&bytes);
            assert!(Decoder::open(&path).is_err(), "{at}: {value}");
        }
    }
}

#[test]
fn a_last_block_without_its_padding_is_whole() {
    let channels = [
        tone(DSD64, 0.1, 1000.0, 0.5),
        tone(DSD64, 0.1, 5000.0, 0.25),
    ];
    let padded = dsf(DSD64, &channels);
    let padding = 4096 - channels[0].len() % 4096;
    let (_dir, path) = saved(&padded);
    let (_, all, _) = decode_all(&path);
    for less in [1, padding] {
        let (_dir, path) = saved(&padded[..padded.len() - less]);
        let (_, samples, outcome) = decode_all(&path);
        assert_eq!(outcome.faults, [], "{less} bytes less");
        assert!(floats(&samples) == floats(&all));
    }
    // One byte of audio less.
    let cut = check(&padded[..padded.len() - padding - 1]);
    assert_eq!(cut.integrity, Integrity::Damaged);
}
