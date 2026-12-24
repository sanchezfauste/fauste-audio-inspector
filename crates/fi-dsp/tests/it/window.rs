use fi_dsp::{kbd, sine, vorbis};

#[test]
fn lapped_windows_keep_the_energy() {
    for (name, window) in [
        ("sine", sine(2048)),
        ("kbd", kbd(2048, 4.0)),
        ("vorbis", vorbis(2048)),
    ] {
        for n in 0..1024 {
            let sum = window[n].powi(2) + window[n + 1024].powi(2);
            assert!((sum - 1.0).abs() < 1e-5, "{name} {n}: {sum}");
            assert!((window[n] - window[2047 - n]).abs() < 1e-6, "{name} {n}");
        }
    }
}
