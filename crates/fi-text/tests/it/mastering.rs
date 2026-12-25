use std::sync::Arc;

use fi_album::{Album, AlbumTrack, Coherence};
use fi_analysis::Report;
use fi_model::{Band, FrameRange, Loudness, Marks, Mastering, Peak};
use fi_text::{LOCALES, Texts};

use crate::explain::report;

const RATE: u64 = 44_100;

/// A track with something to say about everything that can go together.
fn full() -> Report {
    let mastering = Mastering {
        loudness: Some(Loudness {
            integrated: -10.24,
            range: Some(6.1),
            loudest: Some(Peak {
                value: -8.0,
                at: 65 * RATE,
            }),
        }),
        true_peak: Some(Peak {
            value: 1.23,
            at: 70 * RATE,
        }),
        sample_peak_db: Some(-0.01),
        dynamic_range: Some(6.7),
        clipping: Marks {
            ranges: vec![FrameRange {
                start: 61 * RATE,
                end: 61 * RATE + 441,
            }],
            total: 25,
        },
        clipped_longest: 7,
        correlation: Some(-0.62),
        balance_db: Some(-7.0),
        identical: false,
        silent: vec![false, false],
        offset: vec![0.0, -0.02],
        quietest_db: Some(-61.0),
        spectrum: vec![
            Band {
                hz: 63.0,
                db: -20.0,
            },
            Band {
                hz: 1259.9,
                db: -30.0,
            },
        ],
        curve: vec![None, None, Some(-20.0), Some(-9.0)],
    };
    Report {
        mastering,
        ..report()
    }
}

fn said(tag: &str, report: &Report) -> Vec<String> {
    let found = Texts::new(tag).explain(report).mastering;
    found.into_iter().map(|e| e.text).collect()
}

#[test]
fn the_usual_figures_come_first() {
    let line = &said("en-US", &full())[0];
    assert_eq!(line, "DR 7 · −10.2 LUFS · LRA 6.1 LU · 1.2 dBTP");
    let line = &said("es-ES", &full())[0];
    assert_eq!(line, "DR 7 · −10,2 LUFS · LRA 6,1 LU · 1,2 dBTP");
}

#[test]
fn what_is_remarkable_is_said_with_its_place() {
    let explanation = Texts::new("en-US").explain(&full());
    let found = |part: &str| {
        let mut all = explanation.mastering.iter();
        all.find(|e| e.text.contains(part))
            .unwrap_or_else(|| panic!("{part}: {explanation:?}"))
    };
    assert_eq!(found("in 25 places, the first at 1:01").ranges.len(), 1);
    assert_eq!(found("by 1.2 dB, at 1:10").ranges[0].start, 70 * RATE);
    found("low dynamic range");
    found("left channel is 7.0 dB quieter");
    found("cancel each other");
    found("by 2.0 %");
    // The result is about the origin of the track, and stays.
    assert_eq!(explanation.headline, "No indications");
    assert!(
        explanation.summary[0].contains("nothing unusual"),
        "{explanation:?}"
    );
}

#[test]
fn only_music_that_is_loud_is_said_to_be_pushed() {
    let mut report = full();
    assert!(said("en-US", &report)[1].contains("pushed"));
    report.mastering.loudness.as_mut().unwrap().integrated = -34.0;
    let quiet = &said("en-US", &report)[1];
    assert!(quiet.contains("low dynamic range") && !quiet.contains("pushed"));
}

#[test]
fn samples_over_the_limit_are_not_said_to_be_between_samples() {
    let mut report = full();
    report.mastering.sample_peak_db = Some(1.1);
    let all = said("en-US", &report).join("\n");
    assert!(all.contains("goes over the limit by 1.2 dB"), "{all}");
    assert!(!all.contains("Between its samples"), "{all}");
}

#[test]
fn silence_and_short_tracks_say_why_there_is_no_figure() {
    let mut report = report();
    assert_eq!(said("en-US", &report).len(), 1);
    assert!(said("en-US", &report)[0].contains("silent"));
    report.mastering.silent = vec![false];
    assert!(said("en-US", &report)[0].contains("too short"));
    let figures = Texts::new("en-US").figures(&report);
    assert!(
        !figures.iter().any(|(name, _)| name.contains("Loudness")),
        "{figures:?}"
    );
}

#[test]
fn every_figure_is_given_in_every_language() {
    for locale in LOCALES {
        let texts = Texts::new(locale.tag);
        let figures = texts.figures(&full());
        let all = figures.iter().flat_map(|(name, value)| [name, value]);
        for text in all.chain(&said(locale.tag, &full())) {
            assert!(
                !text.contains("figure-") && !text.contains("mastering-"),
                "{text}"
            );
            assert!(!text.contains('{') && !text.contains("NaN"), "{text}");
        }
        for wanted in ["0.00 % · −2.00 %", "−0.62"] {
            let point = texts.get("decimal-separator", &[]);
            let wanted = wanted.replace('.', &point);
            let is_there = figures.iter().any(|(_, value)| value.contains(&wanted));
            assert!(is_there, "{wanted}: {figures:?}");
        }
    }
}

#[test]
fn pictures_are_told_in_words() {
    let texts = Texts::new("en-US");
    let loudness = texts.loudness_picture(&full()).unwrap();
    assert!(loudness.contains("between −20 and −9 LUFS"), "{loudness}");
    let spectrum = texts.spectrum_picture(&full()).unwrap();
    assert!(spectrum.contains("around 63 Hz"), "{spectrum}");
    assert_eq!(texts.hz(1259.9), "1.3 kHz");
    assert_eq!(texts.loudness_picture(&report()), None);
}

#[test]
fn zero_has_no_sign() {
    let texts = Texts::new("es-ES");
    assert_eq!(texts.decimal(-0.04, 1), "0,0");
    assert_eq!(texts.decimal(-0.06, 1), "−0,1");
}

#[test]
fn the_dr_of_an_album_is_the_mean_of_its_tracks() {
    let album = |ranges: &[Option<f32>]| Album {
        folder: "/music".into(),
        tracks: (1..)
            .zip(ranges)
            .map(|(n, range)| {
                let mut report = full();
                report.mastering.dynamic_range = *range;
                if let Some(loudness) = &mut report.mastering.loudness {
                    loudness.integrated = -10.0 - n as f32;
                }
                AlbumTrack {
                    is_kept: false,
                    path: format!("/music/{n}.flac").into(),
                    report: Some(Arc::new(report)),
                }
            })
            .collect(),
        papers: Vec::new(),
        coherence: Coherence::default(),
        cut_at_end: Vec::new(),
    };
    let texts = Texts::new("en-US");
    // 9, 10 and 10 once rounded.
    let said = texts.album_mastering(&album(&[Some(8.6), Some(9.6), Some(10.4)]));
    let said = said.unwrap();
    assert!(
        said.contains("DR 10.") && said.contains("−13.0 to −11.0 LUFS"),
        "{said}"
    );
    // Halves go up, as in the published values.
    let said = texts.album_mastering(&album(&[Some(8.0), Some(9.0)]));
    assert!(said.unwrap().contains("DR 9."));
    assert_eq!(texts.album_mastering(&album(&[Some(8.0)])), None);
    assert_eq!(texts.album_mastering(&album(&[Some(8.0), None])), None);
}
