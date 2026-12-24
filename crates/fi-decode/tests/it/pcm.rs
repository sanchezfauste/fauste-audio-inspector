use fi_model::{Codec, SampleFormat};
use tempfile::tempdir;

use crate::support::wav::{wav_f32, wav_int};
use crate::support::{decode_all, floats, ints, justified};

#[test]
fn sixteen_bit_samples_are_exact() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    let left = vec![0, 1, -1, 32_767, -32_768];
    let right = vec![5, -5, 100, -100, 0];
    let channels = [left, right];
    wav_int(&path, 44_100, 16, &channels);
    let (info, samples, outcome) = decode_all(&path);
    assert_eq!(info.codec, Codec::Pcm);
    assert_eq!(info.sample_rate, 44_100);
    assert_eq!(info.format, Some(SampleFormat::Int { bits: 16 }));
    assert_eq!(info.declared_frames, Some(5));
    assert_eq!(ints(&samples), &justified(&channels, 16));
    assert_eq!(outcome.decoded_frames, 5);
}

#[test]
fn twenty_four_bit_samples_are_exact() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    let channels = [vec![1, -1, 8_388_607, -8_388_608]];
    wav_int(&path, 96_000, 24, &channels);
    let (info, samples, _) = decode_all(&path);
    assert_eq!(info.format, Some(SampleFormat::Int { bits: 24 }));
    assert_eq!(ints(&samples), &justified(&channels, 24));
}

#[test]
fn float_samples_keep_values_over_full_scale() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    let channels = [vec![0.5, 1.5, -2.0]];
    wav_f32(&path, 48_000, &channels);
    let (info, samples, _) = decode_all(&path);
    assert_eq!(info.format, Some(SampleFormat::Float));
    assert_eq!(floats(&samples), &channels.to_vec());
}

#[test]
fn six_channels_stay_six_in_file_order() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    let channels: Vec<Vec<i32>> = (1..=6).map(|n| vec![n; 100]).collect();
    wav_int(&path, 48_000, 16, &channels);
    let (info, samples, _) = decode_all(&path);
    assert_eq!(info.channels, 6);
    assert_eq!(ints(&samples), &justified(&channels, 16));
}

#[test]
fn mono_stays_mono() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.wav");
    wav_int(&path, 44_100, 16, &[vec![7; 10]]);
    let (info, samples, _) = decode_all(&path);
    assert_eq!(info.channels, 1);
    assert_eq!(ints(&samples).len(), 1);
}
