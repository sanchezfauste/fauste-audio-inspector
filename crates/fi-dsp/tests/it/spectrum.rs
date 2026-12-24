use std::f32::consts::TAU;

use fi_dsp::PowerSpectrum;

use crate::noise;

#[test]
fn a_full_scale_sine_reads_zero_db() {
    let mut spectrum = PowerSpectrum::new(4096);
    let frame: Vec<f32> = (0..4096)
        .map(|n| (TAU * 300.0 * n as f32 / 4096.0).sin())
        .collect();
    let mut power = vec![0.0; spectrum.bins()];
    spectrum.add(&frame, &mut power);
    assert_eq!(power.len(), 2049);
    let db = 10.0 * power[300].log10();
    assert!(db.abs() < 0.1, "{db}");
    assert!(power[310] < 1e-8);
}

#[test]
fn noise_reads_the_same_at_every_bin() {
    let mut spectrum = PowerSpectrum::new(256);
    let mut power = vec![0.0; spectrum.bins()];
    for frame in noise(1, 256 * 500).chunks(256) {
        spectrum.add(frame, &mut power);
    }
    let inner = &power[2..126];
    let mean = inner.iter().sum::<f32>() / inner.len() as f32;
    for p in inner {
        assert!((10.0 * (p / mean).log10()).abs() < 1.0);
    }
}
