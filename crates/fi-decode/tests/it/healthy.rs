//! Healthy files that are unusual in some way. None may be called damaged.

use std::path::PathBuf;

use fi_decode::{Decoder, OpenError, Outcome};
use fi_model::{Checksum, Codec, SampleFormat};
use tempfile::{TempDir, tempdir};

use crate::support::flac::{Md5, flac, frame};
use crate::support::wav::wav_int;
use crate::support::{decode_all, fixture, ints, justified, noise};

fn save(name: &str, bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

fn id3v1() -> Vec<u8> {
    [b"TAG".as_slice(), &[b' '; 125]].concat()
}

/// An APEv2 tag of one item, with its header.
fn ape() -> Vec<u8> {
    let item = [&5u32.to_le_bytes()[..], &[0; 4], b"Title\0Hello"].concat();
    let edge = |flags: u32| {
        [
            b"APETAGEX".as_slice(),
            &2000u32.to_le_bytes(),
            &(item.len() as u32 + 32).to_le_bytes(),
            &1u32.to_le_bytes(),
            &flags.to_le_bytes(),
            &[0; 8],
        ]
        .concat()
    };
    [edge(0xa000_0000), item.clone(), edge(0x8000_0000)].concat()
}

#[test]
fn tags_after_a_flac_are_not_damage() {
    let samples = noise(1, 16, 2, 60_000);
    let bytes = flac(44_100, 16, &samples, Md5::Correct).bytes;
    for (name, tail) in [
        ("ID3v1", id3v1()),
        ("APE", ape()),
        ("both", [ape(), id3v1()].concat()),
    ] {
        let (_dir, path) = save("a.flac", &[bytes.clone(), tail].concat());
        let (_, decoded, outcome) = decode_all(&path);
        assert_eq!(outcome.faults, [], "{name}");
        assert_eq!(outcome.checksum, Checksum::Match, "{name}");
        assert_eq!(ints(&decoded), &justified(&samples, 16), "{name}");
    }
}

#[test]
fn stereo_flac_of_32_bits_is_not_supported_rather_than_damaged() {
    let error = Decoder::open(&fixture("stereo32.flac")).err();
    assert!(matches!(error, Some(OpenError::StereoFlac32)), "{error:?}");
}

#[test]
fn a_wav_of_unknown_length_is_whole() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    wav_int(&path, 44_100, 16, &noise(2, 16, 2, 60_000));
    let mut bytes = std::fs::read(&path).unwrap();
    for at in [4, 40] {
        bytes[at..at + 4].fill(0xff);
    }
    std::fs::write(&path, bytes).unwrap();
    let outcome = decode_all(&path).2;
    assert_eq!(outcome.faults, []);
    assert_eq!(outcome.decoded_frames, 60_000);
}

#[test]
fn alac_in_caf_is_whole() {
    let (info, samples, outcome) = decode_all(&fixture("alac16.caf"));
    assert_eq!(info.codec, Codec::Alac);
    assert_eq!(info.format, Some(SampleFormat::Int { bits: 16 }));
    assert_eq!(outcome.faults, []);
    let (_, expected, _) = decode_all(&fixture("tone16.flac"));
    let whole = ints(&expected)[0].len();
    assert!(ints(&samples)[0][..whole] == ints(&expected)[0][..]);
}

#[test]
fn a_flac_cut_from_a_longer_stream_starts_at_zero() {
    let samples = noise(3, 16, 2, 2 * 4096);
    let mut bytes = flac(44_100, 16, &samples, Md5::Zero).bytes[..42].to_vec();
    // No length, no MD5, and frames numbered from 5.
    bytes[21] &= 0xf0;
    bytes[22..26].fill(0);
    for n in 0..2 {
        let block: Vec<&[i32]> = samples
            .iter()
            .map(|c| &c[n * 4096..(n + 1) * 4096])
            .collect();
        bytes.extend(frame(5 + n as u8, 16, &block));
    }
    let (_dir, path) = save("a.flac", &bytes);
    let (_, decoded, outcome) = decode_all(&path);
    assert_eq!(outcome.faults, []);
    assert_eq!(ints(&decoded), &justified(&samples, 16));
}

#[test]
fn an_adts_stream_does_not_state_its_length() {
    let (info, _, outcome) = decode_all(&fixture("tone.aac"));
    assert_eq!(info.codec, Codec::Aac);
    assert_eq!(info.declared_frames, None);
    assert_eq!(outcome.faults, []);
}

#[test]
fn ogg_streams_one_after_another_are_all_read() {
    let once = std::fs::read(fixture("tone.ogg")).unwrap();
    let decoded = |bytes: &[u8]| -> Outcome {
        let (_dir, path) = save("a.ogg", bytes);
        decode_all(&path).2
    };
    let single = decoded(&once);
    let double = decoded(&[once.clone(), once].concat());
    assert_eq!(double.faults, []);
    assert_eq!(double.decoded_frames, 2 * single.decoded_frames);
}
