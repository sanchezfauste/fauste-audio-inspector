use std::f32::consts::TAU;

use fi_dsp::{MP3_LINES, Mp3Filterbank};

use crate::noise;

#[test]
fn a_tone_lands_on_its_line() {
    // The centre of line 200.
    let frequency = 200.5 / (2.0 * MP3_LINES as f32);
    let input: Vec<f32> = (0..Mp3Filterbank::span(40))
        .map(|n| (TAU * frequency * n as f32).sin())
        .collect();
    let mut energy = vec![0.0; MP3_LINES];
    Mp3Filterbank::new().analyze(&input, 0..32, |_, lines| {
        energy.iter_mut().zip(lines).for_each(|(e, l)| *e += l * l);
    });
    let total: f32 = energy.iter().sum();
    let near: f32 = energy[198..=202].iter().sum();
    assert!(near > 0.99 * total, "{}", near / total);
}

#[test]
fn white_noise_has_unit_variance_on_every_line() {
    let subbands = 5..20;
    let count = 300_000;
    let mut energy = vec![0.0f64; subbands.len() * 18];
    let mut seen = 0;
    Mp3Filterbank::new().analyze(
        &noise(5, Mp3Filterbank::span(count)),
        subbands,
        |a, lines| {
            assert_eq!(a, seen);
            seen += 1;
            for (e, l) in energy.iter_mut().zip(lines) {
                *e += f64::from(l * l);
            }
        },
    );
    assert_eq!(seen, count);
    let mean = energy.iter().sum::<f64>() / (energy.len() * count) as f64;
    assert!((mean - 1.0).abs() < 0.03, "{mean}");
    // Neighbouring alignments repeat much of each other, so one line varies
    // more than the mean.
    for e in energy {
        assert!(
            (e / count as f64 - 1.0).abs() < 0.35,
            "{}",
            e / count as f64
        );
    }
}

#[test]
fn it_undoes_an_mp3_decoder() {
    let input: Vec<f32> = include_bytes!("../fixtures/decoded-mp3.s16le")
        .chunks_exact(2)
        .map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])))
        .collect();
    // The noise of rounding to whole numbers has a deviation of 0.29.
    let mut near_zero = vec![0u32; MP3_LINES];
    let count = 6 * MP3_LINES;
    Mp3Filterbank::new().analyze(&input[..Mp3Filterbank::span(count)], 10..22, |a, lines| {
        near_zero[a % MP3_LINES] += lines.iter().filter(|l| l.abs() < 1.0).count() as u32;
    });
    let best = near_zero.iter().max().unwrap();
    let mut others = near_zero.clone();
    others.retain(|n| n != best);
    assert_eq!(others.len(), MP3_LINES - 1);
    let second = others.iter().max().unwrap();
    assert!(*best > 2 * second, "{best} against {second}");
}
