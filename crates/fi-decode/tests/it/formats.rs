use std::sync::atomic::AtomicBool;

use fi_decode::{FileCheck, OpenError, check_file};
use fi_model::{Codec, Integrity, SampleFormat};
use tempfile::tempdir;

use crate::support::wav::wav_int;
use crate::support::{decode_all, fixture, ints, noise};

fn check(name: &str) -> FileCheck {
    check_file(&fixture(name), &AtomicBool::new(false))
        .unwrap()
        .unwrap()
}

#[test]
fn every_format_reports_its_codec() {
    let int = |bits| Some(SampleFormat::Int { bits });
    for (name, codec, lossless, format) in [
        ("tone16.flac", Codec::Flac, true, int(16)),
        ("tone24.flac", Codec::Flac, true, int(24)),
        ("alac16.m4a", Codec::Alac, true, int(16)),
        ("alac24.m4a", Codec::Alac, true, int(24)),
        ("tone16.aiff", Codec::Pcm, true, int(16)),
        ("tone24.aiff", Codec::Pcm, true, int(24)),
        ("tone16.caf", Codec::Pcm, true, int(16)),
        ("cbr.mp3", Codec::Mp3, false, None),
        ("vbr-no-length.mp3", Codec::Mp3, false, None),
        ("tone.m4a", Codec::Aac, false, None),
        ("tone.ogg", Codec::Vorbis, false, None),
    ] {
        let info = check(name).info;
        assert_eq!(info.codec, codec, "{name}");
        assert_eq!(info.codec.is_lossless(), Some(lossless), "{name}");
        assert_eq!((info.sample_rate, info.channels), (44_100, 2), "{name}");
        assert_eq!(info.format, format, "{name}");
    }
}

#[test]
fn lossless_formats_are_bit_exact() {
    for (name, reference) in [
        ("alac16.m4a", "tone16.flac"),
        ("tone16.aiff", "tone16.flac"),
        ("tone16.caf", "tone16.flac"),
        ("alac24.m4a", "tone24.flac"),
        ("tone24.aiff", "tone24.flac"),
    ] {
        let (_, samples, _) = decode_all(&fixture(name));
        let (_, expected, _) = decode_all(&fixture(reference));
        assert!(ints(&samples) == ints(&expected), "{name} differs");
    }
}

#[test]
fn formats_without_a_checksum_cannot_be_verified() {
    let dir = tempdir().unwrap();
    let wav = dir.path().join("a.wav");
    wav_int(&wav, 44_100, 16, &noise(2, 16, 2, 5000));
    let wav = check_file(&wav, &AtomicBool::new(false)).unwrap().unwrap();
    assert_eq!(wav.outcome.faults, []);
    assert_eq!(wav.integrity, Integrity::CannotBeVerified);
    for name in [
        "alac16.m4a",
        "alac24.m4a",
        "tone16.aiff",
        "tone24.aiff",
        "tone16.caf",
        "cbr.mp3",
        "tone.m4a",
        "tone.ogg",
    ] {
        let check = check(name);
        assert_eq!(check.outcome.faults, [], "{name}");
        assert_eq!(check.integrity, Integrity::CannotBeVerified, "{name}");
    }
}

#[test]
fn an_mp3_without_a_length_is_not_truncated() {
    let check = check("vbr-no-length.mp3");
    assert_eq!(check.info.declared_frames, None);
    assert_eq!(check.outcome.faults, []);
    assert!(check.outcome.decoded_frames >= 22_050);
}

#[test]
fn the_content_decides_not_the_extension() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.mp3");
    std::fs::copy(fixture("tone16.flac"), &path).unwrap();
    let check = check_file(&path, &AtomicBool::new(false)).unwrap().unwrap();
    assert_eq!(check.info.codec, Codec::Flac);
    assert_eq!(check.integrity, Integrity::Intact);
}

#[test]
fn not_audio_is_unsupported() {
    let dir = tempdir().unwrap();
    let png = [b"\x89PNG\r\n\x1a\n".as_slice(), &[0; 400]].concat();
    let text = "Just some text. ".repeat(100);
    for bytes in [b"".as_slice(), text.as_bytes(), &png] {
        let path = dir.path().join("a.flac");
        std::fs::write(&path, bytes).unwrap();
        let result = check_file(&path, &AtomicBool::new(false));
        assert!(
            matches!(
                result,
                Err(OpenError::Unsupported | OpenError::Malformed(_))
            ),
            "{result:?}"
        );
    }
    for path in [dir.path().join("missing.flac"), dir.path().to_owned()] {
        let result = check_file(&path, &AtomicBool::new(false));
        assert!(matches!(result, Err(OpenError::Io(_))), "{result:?}");
    }
}

#[test]
fn a_cancelled_check_returns_none() {
    let result = check_file(&fixture("tone16.flac"), &AtomicBool::new(true));
    assert!(matches!(result, Ok(None)), "{result:?}");
}
