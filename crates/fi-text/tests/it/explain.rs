use fi_analysis::{Coverage, Limit, Report};
use fi_decode::{OpenError, Outcome};
use fi_model::{
    BandHoles, Checksum, Codec, CodecFamily, Cutoff, DecodeFault, EffectiveBits, FrameRange,
    Framing, Headline, Integrity, Level, LossyEvidence, RateWall, Reason, SampleFormat, Share,
    StreamInfo,
};
use fi_text::{Explanation, Texts};

const RATE: u64 = 44_100;

/// A clean track of 200 seconds, analysed in 20 parts.
fn report() -> Report {
    let share = Share { parts: 20, of: 20 };
    Report {
        info: StreamInfo {
            codec: Codec::Flac,
            sample_rate: RATE as u32,
            channels: 2,
            format: Some(SampleFormat::Int { bits: 16 }),
            declared_frames: Some(200 * RATE),
        },
        outcome: Outcome {
            checksum: Checksum::Match,
            decoded_frames: 200 * RATE,
            faults: Vec::new(),
            faults_omitted: 0,
        },
        integrity: Integrity::Intact,
        lossy: LossyEvidence::default(),
        lossy_origin: Level::NoIndications,
        wall: None,
        upsampled: Level::NotAssessed(Reason::RateTooLow),
        bits: Some(EffectiveBits {
            used: 16,
            stated: 16,
        }),
        headline: Headline::NoIndications,
        limits: vec![Limit::HighBitrateLossy],
        coverage: Coverage {
            framing: share,
            cutoff: share,
            holes: share,
            upsampling: share,
        },
        parts: Vec::new(),
        thresholds_version: 1,
    }
}

fn ranges(parts: std::ops::Range<u64>) -> Vec<FrameRange> {
    parts
        .map(|n| FrameRange {
            start: n * 10 * RATE,
            end: n * 10 * RATE + 32_768,
        })
        .collect()
}

fn lossy(level: Level) -> Report {
    let mut report = report();
    report.lossy = LossyEvidence {
        cutoff: Some(Cutoff {
            hz: 16_040,
            drop_db: 50.0,
            share: Share { parts: 19, of: 20 },
            ranges: ranges(0..19),
        }),
        framing: Some(Framing {
            family: CodecFamily::Mp3,
            score: 40.0,
            share: Share { parts: 20, of: 20 },
            ranges: ranges(0..20),
        }),
        holes: None,
    };
    report.lossy_origin = level;
    report.headline = match level {
        Level::AlmostCertain => Headline::AlmostCertain,
        _ => Headline::Suspicious,
    };
    report
}

fn raised(level: Level) -> Report {
    let mut report = report();
    report.info.sample_rate = 96_000;
    report.wall = Some(RateWall {
        source_rate: 44_100,
        empty_above: true,
        share: Share { parts: 20, of: 20 },
        ranges: ranges(0..20),
    });
    report.upsampled = level;
    report.headline = Headline::Suspicious;
    report
}

fn english(report: &Report) -> Explanation {
    Texts::new("en-US").explain(report)
}

fn everything(explanation: &Explanation) -> String {
    let Explanation {
        headline,
        summary,
        evidence,
        alternatives,
        advice,
        limits,
        calibration,
    } = explanation;
    let mut all = vec![headline.clone()];
    all.extend(summary.clone());
    all.extend(evidence.iter().map(|e| e.text.clone()));
    for more in [alternatives, advice, limits, calibration] {
        all.extend(more.clone());
    }
    all.join("\n")
}

#[test]
fn a_lossy_origin_names_its_codec_and_its_evidence() {
    let explanation = english(&lossy(Level::AlmostCertain));
    assert_eq!(explanation.headline, "Lossy almost certain");
    assert_eq!(
        explanation.summary,
        ["This audio was very probably made from a lossy file (MP3)."]
    );
    assert_eq!(
        explanation.evidence[0].text,
        "The sound stops abruptly at 16.0 kHz. Found in 19 of the 20 parts analysed (95 %), \
         throughout the track."
    );
    assert_eq!(explanation.evidence[1].ranges.len(), 20);
    assert!(!explanation.alternatives.is_empty() && !explanation.advice.is_empty());
}

#[test]
fn spanish_is_spanish() {
    let explanation = Texts::new("es-ES").explain(&lossy(Level::AlmostCertain));
    assert_eq!(explanation.headline, "Origen con pérdida casi seguro");
    assert!(explanation.evidence[0].text.contains("en 16,0 kHz."));
}

#[test]
fn v6_part_of_a_track_is_named_by_its_time() {
    let mut report = lossy(Level::Suspicious);
    let framing = report.lossy.framing.as_mut().unwrap();
    framing.share.parts = 7;
    framing.ranges = ranges(7..14);
    let text = &english(&report).evidence[1].text;
    assert!(
        text.ends_with("Found in 7 of the 20 parts analysed (35 %), between 1:10 and 2:11."),
        "{text}"
    );
}

#[test]
fn v10_no_indications_says_what_it_cannot_rule_out() {
    let explanation = english(&report());
    assert_eq!(explanation.headline, "No indications");
    assert!(explanation.summary[0].contains("does not prove"));
    assert!(
        explanation
            .limits
            .iter()
            .any(|l| l.contains("high quality"))
    );
}

#[test]
fn partial_coverage_is_said() {
    let mut report = report();
    report.coverage.framing.parts = 4;
    let limits = english(&report).limits;
    assert!(
        limits.contains(&"4 of the 20 parts of the track could be examined.".to_owned()),
        "{limits:?}"
    );
}

#[test]
fn upsampling_names_both_rates() {
    let explanation = english(&raised(Level::Suspicious));
    assert_eq!(
        explanation.summary,
        ["This audio may have been made at 44.1 kHz and raised to 96 kHz later."]
    );
    let mut certain = raised(Level::AlmostCertain);
    certain.headline = Headline::AlmostCertain;
    assert_eq!(english(&certain).headline, "Upsampling almost certain");
}

#[test]
fn padding_is_stated_as_a_fact() {
    let mut report = report();
    report.bits = Some(EffectiveBits {
        used: 16,
        stated: 24,
    });
    report.headline = Headline::Suspicious;
    let explanation = english(&report);
    assert_eq!(
        explanation.summary,
        ["Only 16 of its 24 bits carry information."]
    );
    assert!(explanation.evidence[0].text.contains("lowest 8 bits"));
    assert!(explanation.calibration.is_empty(), "an exact count");
}

#[test]
fn damage_does_not_hide_the_other_results() {
    let mut report = lossy(Level::AlmostCertain);
    report.integrity = Integrity::Damaged;
    report.headline = Headline::Damaged;
    report.outcome.checksum = Checksum::Mismatch;
    report.outcome.faults = vec![DecodeFault::Gap(FrameRange {
        start: 65 * RATE,
        end: 66 * RATE,
    })];
    let explanation = english(&report);
    assert_eq!(explanation.headline, "Damaged");
    assert_eq!(explanation.summary.len(), 2, "{:?}", explanation.summary);
    let text = everything(&explanation);
    assert!(
        text.contains("Audio is missing between 1:05 and 1:06."),
        "{text}"
    );
    assert!(text.contains("(MP3)"));
}

#[test]
fn many_faults_are_counted_and_not_listed() {
    let mut report = report();
    report.integrity = Integrity::Damaged;
    report.headline = Headline::Damaged;
    let fault = |n| DecodeFault::CorruptPacket { at: n * RATE };
    report.outcome.faults = (0..50).map(fault).collect();
    report.outcome.faults_omitted = 10;
    let evidence = english(&report).evidence;
    assert_eq!(evidence.len(), 6);
    assert_eq!(evidence[5].text, "There are 55 more faults.");
}

#[test]
fn evidence_in_a_result_that_was_not_assessed_is_still_shown() {
    let mut report = lossy(Level::NotAssessed(Reason::TooShort));
    report.headline = Headline::NotAssessed;
    let explanation = english(&report);
    assert_eq!(explanation.headline, "Not assessed");
    assert!(explanation.summary[0].ends_with("the track is too short."));
    assert_eq!(explanation.evidence.len(), 2);
}

#[test]
fn an_unknown_format_is_not_called_lossy() {
    let mut report = report();
    report.info.codec = Codec::Other("x".to_owned());
    report.lossy_origin = Level::NotAssessed(Reason::LossyFormat);
    report.headline = Headline::NotAssessed;
    let summary = &english(&report).summary[0];
    assert!(summary.contains("not known to be lossless"), "{summary}");
}

#[test]
fn every_level_reason_and_limit_has_a_text() {
    for tag in ["en-US", "es-ES"] {
        let texts = Texts::new(tag);
        let mut reports = vec![
            lossy(Level::Suspicious),
            raised(Level::Suspicious),
            raised(Level::AlmostCertain),
        ];
        for reason in [
            Reason::LossyFormat,
            Reason::TooShort,
            Reason::TooQuiet,
            Reason::NoHighSound,
            Reason::Repeating,
            Reason::TooDamaged,
            Reason::RateNotCovered,
            Reason::RateTooLow,
        ] {
            let mut report = report();
            report.lossy_origin = Level::NotAssessed(reason);
            report.upsampled = Level::NotAssessed(reason);
            report.headline = Headline::NotAssessed;
            reports.push(report);
        }
        let mut rest = lossy(Level::Suspicious);
        rest.lossy.holes = Some(BandHoles {
            from_hz: 16_000,
            share: Share { parts: 5, of: 20 },
            ranges: ranges(1..6),
        });
        rest.limits = vec![
            Limit::HighBitrateLossy,
            Limit::ResampledLossy,
            Limit::NotCoveredCodecs,
            Limit::FramingNotCovered,
            Limit::HiddenPadding,
            Limit::GentleUpsampling,
        ];
        rest.outcome.faults = vec![
            DecodeFault::Truncated {
                expected: 9,
                decoded: 1,
            },
            DecodeFault::Incomplete {
                expected: 9,
                decoded: 1,
            },
            DecodeFault::NonFinite {
                first_at: 3,
                count: 1,
            },
        ];
        rest.integrity = Integrity::Damaged;
        reports.push(rest);
        for report in &reports {
            let text = everything(&texts.explain(report));
            // A missing message shows as its key, a missing value as {$name}.
            for line in text.lines() {
                assert!(line.contains(' ') || !line.contains('-'), "{line}");
                assert!(!line.contains('{'), "{line}");
            }
        }
        for error in [
            OpenError::Unsupported,
            OpenError::StereoFlac32,
            OpenError::NoAudio,
            OpenError::Malformed("x".to_owned()),
        ] {
            let line = texts.error(&error);
            assert!(line.contains(' ') && !line.contains('{'), "{line}");
        }
    }
}

#[test]
fn counts_are_shown_with_their_total() {
    let said = english(&lossy(Level::AlmostCertain)).calibration;
    assert_eq!(
        said[0],
        "In tests with 61 genuine tracks from 5 albums, none gave this result."
    );
    assert!(said[1].contains("one musical style"), "{said:?}");
}

#[test]
fn upsampling_says_that_it_was_not_tested() {
    let said = english(&raised(Level::Suspicious)).calibration;
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("has not been tested"), "{said:?}");
}

#[test]
fn a_clean_result_claims_no_reliability() {
    assert!(english(&report()).calibration.is_empty());
}
