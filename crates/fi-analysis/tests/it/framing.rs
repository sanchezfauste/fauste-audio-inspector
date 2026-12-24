use std::f64::consts::TAU;
use std::path::Path;

use fi_analysis::{FramingDetector, Part, combine_framing};
use fi_decode::{Decoder, Samples};
use fi_model::{CodecFamily, Cutoff, Framing, Level, LossyEvidence, Share, Trust, lossy_origin};

use crate::support::{RATE, Random, coded, music, parts, rounded};

const LEN: usize = 6 * Part::FRAMES;

fn detect(channels: &[Vec<f32>]) -> Option<Framing> {
    let mut detector = FramingDetector::new(RATE);
    let found: Vec<_> = parts(channels, 20_000)
        .iter()
        .map(|part| (part.range(), detector.part(part)))
        .collect();
    combine_framing(&found)
}

fn whole(framing: &Framing) -> bool {
    framing.share.parts == framing.share.of && framing.share.of >= 8
}

#[test]
fn quantised_audio_shows_its_framing() {
    let track = coded(&music(1, RATE, LEN + 777), 1.5);
    let trimmed: Vec<Vec<f32>> = track.iter().map(|c| c[777..].to_vec()).collect();
    let framing = detect(&rounded(trimmed)).unwrap();
    assert_eq!(framing.family, CodecFamily::Aac);
    assert!(whole(&framing), "{framing:?}");
}

#[test]
fn an_mp3_shows_its_framing() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/synthetic.mp3");
    let mut decoder = Decoder::open(&path).unwrap();
    let mut track = vec![Vec::new(); 2];
    while let Some(block) = decoder.next_block() {
        let Samples::Float(channels) = block.samples else {
            panic!("an MP3 decodes to floats");
        };
        track
            .iter_mut()
            .zip(channels)
            .for_each(|(t, c)| t.extend(c));
    }
    let framing = detect(&rounded(track)).unwrap();
    assert_eq!(framing.family, CodecFamily::Mp3);
    assert!(framing.share.parts >= framing.share.of - 1, "{framing:?}");
}

#[test]
fn untouched_audio_has_no_framing() {
    std::thread::scope(|scope| {
        for first in 0..4 {
            scope.spawn(move || {
                for seed in (first..12).step_by(4) {
                    let track = rounded(music(seed, RATE, 4 * Part::FRAMES));
                    assert_eq!(detect(&track), None, "seed {seed}");
                }
            });
        }
    });
}

#[test]
fn silence_has_no_framing() {
    let mut detector = FramingDetector::new(RATE);
    let mut random = Random::new(1);
    let silence = vec![vec![0.0; Part::FRAMES]; 2];
    let noise = (0..Part::FRAMES).map(|_| (random.gauss() / 32_768.0).round() as f32 * 0.0);
    let hiss = vec![noise.collect(); 2];
    for channels in [silence, rounded(hiss)] {
        let part = Part { start: 0, channels };
        assert_eq!(detector.part(&part), None);
    }
}

#[test]
fn identical_channels_are_assessed() {
    let coded = coded(&music(2, RATE, LEN)[..1], 1.5);
    let twice = vec![coded[0].clone(), coded[0].clone()];
    assert!(whole(&detect(&rounded(coded)).unwrap()));
    assert!(whole(&detect(&rounded(twice)).unwrap()));
}

#[test]
fn a_side_signal_is_enough() {
    let track = music(3, RATE, LEN);
    let mid: Vec<f32> = track[0].iter().zip(&track[1]).map(|(l, r)| l + r).collect();
    let side = track[0].iter().zip(&track[1]).map(|(l, r)| l - r).collect();
    let side = &coded(&[side], 1.5)[0];
    let joined = |sign: f32| {
        let samples = mid.iter().zip(side).map(|(m, s)| (m + sign * s) / 2.0);
        samples.collect::<Vec<f32>>()
    };
    assert!(whole(
        &detect(&rounded(vec![joined(1.0), joined(-1.0)])).unwrap()
    ));
}

#[test]
fn regular_signals_are_not_almost_certain() {
    let signal = |f: &dyn Fn(usize) -> f64| {
        let mono: Vec<f32> = (0..LEN).map(|n| f(n) as f32).collect();
        rounded(vec![mono.clone(), mono])
    };
    let clicks = |every: usize| move |n: usize| if n.is_multiple_of(every) { 0.8 } else { 0.0 };
    let tone = |n: usize| 0.5 * (TAU * 9_876.0 * n as f64 / 44_100.0).sin();
    let square = |n: usize| if n % 64 < 32 { 0.4 } else { -0.4 };
    for (name, track) in [
        ("clicks every 576", signal(&clicks(576))),
        ("clicks every 1024", signal(&clicks(1024))),
        ("clicks every 1152", signal(&clicks(1152))),
        ("tone", signal(&tone)),
        ("square", signal(&square)),
    ] {
        let evidence = LossyEvidence {
            framing: detect(&track),
            cutoff: Some(Cutoff {
                hz: 16_000,
                drop_db: 60.0,
                share: Share { parts: 1, of: 1 },
                ranges: Vec::new(),
            }),
            holes: None,
        };
        let trust = Trust {
            cutoff: true,
            framing: true,
            holes: true,
            upsampling: true,
        };
        let level = lossy_origin(&evidence, &trust);
        assert_ne!(level, Level::AlmostCertain, "{name}: {evidence:?}");
    }
}
