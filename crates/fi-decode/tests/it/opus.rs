use std::path::Path;
use std::sync::atomic::AtomicBool;

use fi_decode::{Decoder, FileCheck, OpenError, Variant, check_file};
use fi_model::{Codec, DecodeFault, Integrity};
use tempfile::tempdir;

use crate::support::{decode_all, fixture, floats};

fn check(path: &Path) -> FileCheck {
    check_file(path, &AtomicBool::new(false)).unwrap().unwrap()
}

/// The amplitude of a tone in a signal at 48 kHz.
fn amplitude(samples: &[f32], hz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in samples.iter().enumerate() {
        let phase = std::f64::consts::TAU * hz * i as f64 / 48_000.0;
        re += f64::from(*v) * phase.cos();
        im += f64::from(*v) * phase.sin();
    }
    2.0 * re.hypot(im) / samples.len() as f64
}

#[test]
fn tones_keep_their_level() {
    let (info, samples, outcome) = decode_all(&fixture("tone.opus"));
    assert_eq!(info.codec, Codec::Opus);
    assert_eq!(info.codec.is_lossless(), Some(false));
    assert_eq!((info.sample_rate, info.channels), (48_000, 2));
    assert_eq!(info.format, None);
    assert_eq!(outcome.faults, []);
    assert!(outcome.decoded_frames.abs_diff(24_000) < 1000);
    let channels = floats(&samples);
    // From `tone.py`, away from the edges.
    for (channel, hz, level) in [
        (0, 440.0, 0.4),
        (0, 3000.0, 0.2),
        (1, 660.0, 0.3),
        (1, 5000.0, 0.2),
    ] {
        let found = amplitude(&channels[channel][4800..19_200], hz);
        assert!((found - level).abs() < 0.02, "{hz} Hz: {found}");
    }
}

#[test]
fn a_healthy_file_cannot_be_verified() {
    assert_eq!(
        check(&fixture("tone.opus")).integrity,
        Integrity::CannotBeVerified
    );
}

#[test]
fn damage_is_seen() {
    let bytes = std::fs::read(fixture("tone.opus")).unwrap();
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.opus");
    let mut damaged = bytes.clone();
    damaged[9000] ^= 0xFF;
    std::fs::write(&path, damaged).unwrap();
    let checked = check(&path);
    assert_eq!(checked.integrity, Integrity::Damaged);
    assert!(!matches!(
        checked.outcome.faults.as_slice(),
        [DecodeFault::NonFinite { .. }]
    ));
}

#[test]
fn more_than_two_channels_are_named() {
    let mut bytes = std::fs::read(fixture("tone.opus")).unwrap();
    let head = bytes.windows(8).position(|w| w == b"OpusHead").unwrap();
    bytes[head + 9] = 6;
    bytes[head + 18] = 1;
    // The page needs its sum right: symphonia drops it otherwise.
    bytes[22..26].fill(0);
    let end = 27 + usize::from(bytes[26]) + usize::from(bytes[27]);
    let crc = bytes[..end].iter().fold(0u32, |crc, byte| {
        (0..8).fold(crc ^ (u32::from(*byte) << 24), |c, _| {
            (c << 1) ^ if c >> 31 == 1 { 0x04c1_1db7 } else { 0 }
        })
    });
    bytes[22..26].copy_from_slice(&crc.to_le_bytes());
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.opus");
    std::fs::write(&path, bytes).unwrap();
    let error = Decoder::open(&path).err();
    assert!(
        matches!(error, Some(OpenError::Variant(Variant::MultichannelOpus))),
        "{error:?}"
    );
}
