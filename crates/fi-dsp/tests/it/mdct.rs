use std::f64::consts::PI;

use fi_dsp::{Mdct, kbd, sine};

use crate::noise;

fn basis(lines: usize, n: usize, k: usize) -> f64 {
    let (len, n, k) = (lines as f64, n as f64, k as f64);
    (PI / len * (n + 0.5 + len / 2.0) * (k + 0.5)).cos() * (2.0 / len).sqrt()
}

#[test]
fn it_matches_the_definition() {
    for lines in [64, 1024] {
        let window = sine(2 * lines);
        let input = noise(2, 2 * lines);
        let mut out = vec![0.0; lines];
        Mdct::new(&window).transform(&input, &mut out);
        for (k, fast) in out.iter().enumerate().step_by(7) {
            let direct: f64 = (0..2 * lines)
                .map(|n| f64::from(input[n] * window[n]) * basis(lines, n, k))
                .sum();
            assert!((direct - f64::from(*fast)).abs() < 1e-4, "{lines} {k}");
        }
    }
}

#[test]
fn white_noise_keeps_its_variance() {
    let mut mdct = Mdct::new(&kbd(2048, 4.0));
    let mut out = vec![0.0; 1024];
    let mut sum = 0.0;
    for frame in noise(3, 2048 * 100).chunks(2048) {
        mdct.transform(frame, &mut out);
        sum += out.iter().map(|v| f64::from(v * v)).sum::<f64>();
    }
    let variance = sum / (100.0 * 1024.0);
    assert!((variance - 1.0).abs() < 0.03, "{variance}");
}

#[test]
fn overlap_add_restores_the_signal() {
    let lines = 64;
    let window = sine(2 * lines);
    let mut mdct = Mdct::new(&window);
    let input = noise(4, 4 * lines);
    let mut output = vec![0.0; input.len()];
    let mut coefs = vec![0.0; lines];
    for start in (0..=2 * lines).step_by(lines) {
        mdct.transform(&input[start..start + 2 * lines], &mut coefs);
        for n in 0..2 * lines {
            let sum: f64 = (0..lines)
                .map(|k| f64::from(coefs[k]) * basis(lines, n, k))
                .sum();
            output[start + n] += sum * f64::from(window[n]);
        }
    }
    for n in lines..3 * lines {
        assert!((output[n] - f64::from(input[n])).abs() < 1e-4, "{n}");
    }
}
