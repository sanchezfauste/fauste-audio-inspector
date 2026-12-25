use fi_analysis::{Coverage, Limit, Report};
use fi_decode::{OpenError, Outcome, Variant};
use fi_model::{
    BandHoles, Checksum, Codec, CodecFamily, Cutoff, DecodeFault, EffectiveBits, FrameRange,
    Framing, Headline, Integrity, Level, LossyEvidence, RateWall, Reason, SampleFormat, Share,
    StreamInfo,
};
use fi_text::{Explanation, Texts};

const RATE: u64 = 44_100;

/// A clean track of 200 seconds, analysed in 20 parts.
pub fn report() -> Report {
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
        damage: None,
        sums: None,
        mastering: fi_model::Mastering::default(),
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

pub fn lossy(level: Level) -> Report {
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
        listen,
        mastering,
        alternatives,
        advice,
        limits,
        calibration,
    } = explanation;
    let mut all = vec![headline.clone()];
    all.extend(summary.clone());
    let found = evidence.iter().chain(listen).chain(mastering);
    all.extend(found.map(|e| e.text.clone()));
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
            OpenError::Variant(Variant::HybridWavPack),
            OpenError::Variant(Variant::MultichannelWavPack),
            OpenError::Variant(Variant::DsdWavPack),
            OpenError::Variant(Variant::CompressedDsd),
            OpenError::Variant(Variant::MultichannelOpus),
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
    assert!(said[1].contains("by one artist"), "{said:?}");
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

/// Whether a line contains `part`.
fn says(lines: &[String], part: &str) -> bool {
    lines.iter().any(|line| line.contains(part))
}

fn padded(used: u8, stated: u8) -> Report {
    let mut report = report();
    report.bits = Some(EffectiveBits { used, stated });
    report.headline = Headline::Suspicious;
    report
}

fn damaged(fault: DecodeFault) -> Report {
    let mut report = report();
    report.integrity = Integrity::Damaged;
    report.headline = Headline::Damaged;
    report.outcome.faults = vec![fault];
    report
}

#[test]
fn v6_throughout_means_the_whole_track() {
    // Sound in the first six parts only, and evidence in all of them.
    let mut report = lossy(Level::AlmostCertain);
    let framing = report.lossy.framing.as_mut().unwrap();
    framing.share = Share { parts: 6, of: 6 };
    framing.ranges = ranges(0..6);
    report.coverage.framing.parts = 6;
    let explanation = english(&report);
    let text = &explanation.evidence[1].text;
    assert!(
        text.ends_with("Found in 6 of the 6 parts analysed (100 %), between 0:00 and 0:51."),
        "{text}"
    );
    let limits = &explanation.limits;
    assert!(says(limits, "6 of the 20 parts of the track"), "{limits:?}");
}

#[test]
fn unused_bits_are_explained_by_their_number() {
    let explain = |used, stated| english(&padded(used, stated));
    assert!(says(&explain(16, 24).alternatives, "A 16-bit master"));
    for (used, stated) in [(24, 32), (20, 24), (15, 16)] {
        let said = explain(used, stated).alternatives;
        assert!(!says(&said, "16-bit"), "{said:?}");
        assert!(says(&said, &format!("{used} bits")), "{said:?}");
    }
    let one = &explain(15, 16).evidence[0].text;
    assert_eq!(one, "The lowest bit of every sample is zero.");
}

#[test]
fn advice_on_upsampling_is_no_surer_than_the_result() {
    let mut report = raised(Level::Suspicious);
    assert!(says(
        &english(&report).advice,
        "If so, it needs no replacement"
    ));
    report.wall.as_mut().unwrap().empty_above = false;
    assert!(!says(&english(&report).advice, "no replacement"));
    report.wall.as_mut().unwrap().empty_above = true;
    report.integrity = Integrity::Damaged;
    report.headline = Headline::Damaged;
    assert!(!says(&english(&report).advice, "no replacement"));
}

#[test]
fn framing_is_no_surer_than_the_result() {
    let text = |level| english(&lossy(level)).evidence[1].text.clone();
    assert!(text(Level::AlmostCertain).starts_with("There are traces of MP3 encoding"));
    assert!(text(Level::Suspicious).starts_with("There are traces like those"));
}

#[test]
fn calibration_is_quoted_only_for_what_was_tested() {
    let mut high = lossy(Level::Suspicious);
    high.info.sample_rate = 96_000;
    let mut deep = lossy(Level::Suspicious);
    deep.info.format = Some(SampleFormat::Int { bits: 24 });
    for report in [high, deep] {
        let said = english(&report).calibration;
        assert!(!says(&said, "61 genuine"), "{said:?}");
        assert!(says(&said, "all were at 44.1 kHz and 16 bits"), "{said:?}");
    }
    let mut filtered = lossy(Level::Suspicious);
    filtered.lossy.framing = None;
    let said = english(&filtered).calibration;
    assert!(says(&said, "steep filter at 20 kHz"), "{said:?}");
    let said = english(&lossy(Level::Suspicious)).calibration;
    assert!(!says(&said, "steep filter"), "{said:?}");
}

#[test]
fn a_clean_check_is_said_when_another_could_not_be_done() {
    let mut report = report();
    report.info.sample_rate = 96_000;
    report.upsampled = Level::NotAssessed(Reason::NoHighSound);
    report.headline = Headline::NotAssessed;
    let summary = english(&report).summary;
    assert!(
        says(&summary, "lossy origin found nothing unusual"),
        "{summary:?}"
    );
}

#[test]
fn short_damage_is_said_by_its_length() {
    let gap = |start: u64, frames| {
        let range = FrameRange {
            start,
            end: start + frames,
        };
        english(&damaged(DecodeFault::Gap(range))).evidence[0]
            .text
            .clone()
    };
    assert_eq!(
        gap(29 * RATE + 10, 4096),
        "93 ms of audio are missing at 0:29."
    );
    assert_eq!(gap(0, 1), "1 ms of audio are missing at 0:00.");
    let expected = 30 * RATE;
    let decoded = expected - 441;
    let ends = damaged(DecodeFault::Truncated { expected, decoded });
    assert_eq!(
        english(&ends).evidence[0].text,
        "The file ends early: the last 10 ms are missing."
    );
    let ends = damaged(DecodeFault::Incomplete { expected, decoded });
    assert_eq!(
        english(&ends).evidence[0].text,
        "The last 10 ms of the file could not be read."
    );
}

#[test]
fn a_lossy_format_is_said_plainly() {
    let mut report = report();
    report.info.codec = Codec::Mp3;
    report.lossy_origin = Level::NotAssessed(Reason::LossyFormat);
    report.upsampled = Level::NotAssessed(Reason::LossyFormat);
    report.headline = Headline::NotAssessed;
    let explanation = english(&report);
    assert_eq!(
        explanation.summary,
        ["This file is in a lossy format, so there is no lossy origin to look for."]
    );
    assert_eq!(explanation.advice, ["Nothing needs to be done."]);
}

#[test]
fn a_file_that_cannot_be_verified_says_why() {
    let mut report = report();
    report.integrity = Integrity::CannotBeVerified;
    assert!(says(&english(&report).limits, "carries no checksum"));
}

#[test]
fn no_combination_contradicts_itself() {
    let levels = [
        Level::AlmostCertain,
        Level::Suspicious,
        Level::NoIndications,
    ];
    let mut seen = 0;
    for origin in levels {
        for raised_level in levels {
            for (assessed, damage) in [(20, false), (20, true), (6, false), (6, true)] {
                for (used, stated) in [(16, 16), (16, 24), (24, 24), (23, 24)] {
                    for empty_above in [true, false] {
                        let mut report = report();
                        report.coverage.framing.parts = assessed;
                        report.coverage.cutoff.parts = assessed;
                        let share = Share {
                            parts: assessed,
                            of: assessed,
                        };
                        if origin != Level::NoIndications {
                            report.lossy = lossy(origin).lossy;
                            let framing = report.lossy.framing.as_mut().unwrap();
                            framing.share = share;
                            framing.ranges = ranges(0..assessed.into());
                            report.lossy.holes = Some(BandHoles {
                                from_hz: 16_000,
                                share,
                                ranges: ranges(0..assessed.into()),
                            });
                        }
                        report.lossy_origin = origin;
                        report.upsampled = raised_level;
                        if raised_level != Level::NoIndications {
                            report.info.sample_rate = 96_000;
                            report.wall = Some(RateWall {
                                source_rate: 44_100,
                                empty_above,
                                share,
                                ranges: ranges(0..assessed.into()),
                            });
                        }
                        report.bits = Some(EffectiveBits { used, stated });
                        if damage {
                            report.integrity = Integrity::Damaged;
                            report.headline = Headline::Damaged;
                        }
                        let e = english(&report);
                        let all = everything(&e);
                        let evidence: Vec<String> =
                            e.evidence.iter().map(|e| e.text.clone()).collect();
                        // The cutoff of `lossy` is in 19 of 20 parts.
                        let others = evidence.iter().filter(|t| !t.contains("stops abruptly"));
                        for text in others {
                            assert!(assessed == 20 || !text.contains("throughout"), "{all}");
                        }
                        let no_need = says(&e.advice, "no replacement");
                        assert!(!no_need || (empty_above && !damage), "{all}");
                        assert!(!damage || !says(&e.advice, "Nothing needs"), "{all}");
                        let quoted = says(&e.calibration, "61 genuine");
                        assert!(!quoted || report.info.sample_rate == 44_100, "{all}");
                        // Each kind of evidence has an innocent explanation.
                        assert!(e.alternatives.len() >= e.evidence.len(), "{all}");
                        assert!(!e.summary.is_empty() && !e.advice.is_empty(), "{all}");
                        let mut advice = e.advice.clone();
                        advice.sort();
                        advice.dedup();
                        assert_eq!(advice.len(), e.advice.len(), "{all}");
                        seen += 1;
                    }
                }
            }
        }
    }
    assert_eq!(seen, 288);
}

#[test]
fn the_format_is_said_as_people_write_it() {
    let texts = Texts::new("en-US");
    let mut info = report().info;
    assert_eq!(texts.format(&info), "FLAC · 44.1 kHz · 16 bits");
    let polish = Texts::new("pl-PL").format(&info);
    assert_eq!(polish, "FLAC · 44,1 kHz · 16 bitów");
    info.codec = Codec::Mp3;
    info.format = None;
    assert_eq!(texts.format(&info), "MP3 · 44.1 kHz");
    info.codec = Codec::Pcm;
    info.format = Some(SampleFormat::Float);
    info.sample_rate = 96_000;
    assert_eq!(texts.format(&info), "PCM · 96 kHz · float");
}

#[test]
fn figures_say_what_was_measured() {
    let figures = Texts::new("en-US").figures(&lossy(Level::Suspicious));
    let value = |name: &str| {
        let found = figures.iter().find(|(n, _)| n == name);
        found.unwrap_or_else(|| panic!("{name}")).1.as_str()
    };
    assert_eq!(value("Length"), "3:20");
    assert_eq!(value("Cutoff frequency"), "16.0 kHz, falls 50 dB");
    assert_eq!(value("Codec framing"), "MP3, score 40.0");
    assert_eq!(value("High-frequency holes"), "not found");
    assert_eq!(value("Upsampling"), "not examined");
    assert_eq!(value("Effective bits"), "16 of 16");
    assert_eq!(value("Checksum"), "matches");
}

#[test]
fn terms_are_found_inside_sentences() {
    for tag in ["en-US", "es-ES"] {
        let texts = Texts::new(tag);
        let sentence = &texts.explain(&lossy(Level::AlmostCertain)).evidence[0].text;
        let pieces = texts.terms(sentence);
        let whole: String = pieces.iter().map(|piece| piece.text).collect();
        assert_eq!(&whole, sentence);
        let explained: Vec<&str> = pieces
            .iter()
            .filter(|piece| piece.help.is_some())
            .map(|piece| piece.text)
            .collect();
        assert_eq!(explained.len(), 2, "{explained:?}");
        assert!(explained.contains(&"kHz"), "{explained:?}");
    }
    // Inside another word it is not the term.
    let english = Texts::new("en-US");
    let pieces = english.terms("glossy bitsy masterful");
    assert!(pieces.iter().all(|piece| piece.help.is_none()));
}

#[test]
fn the_marks_of_an_axis_say_their_time() {
    let texts = Texts::new("en-US");
    let time = |seconds, step| texts.time(seconds, step);
    assert_eq!(time(0.0, 10.0), "0:00");
    assert_eq!(time(70.0, 10.0), "1:10");
    // Sums of steps are not exact.
    assert_eq!(time(0.1 * 3.0, 0.1), "0:00.3");
    assert_eq!(time(12.0 - 1e-9, 0.5), "0:12.0");
    assert_eq!(time(59.99, 0.01), "0:59.99");
}

#[test]
fn a_check_that_was_not_made_has_no_result() {
    let mut report = lossy(Level::NoIndications);
    report.lossy = fi_model::LossyEvidence::default();
    report.coverage.framing.parts = 0;
    report.coverage.cutoff.parts = 0;
    report.coverage.holes.parts = 0;
    report.outcome.checksum = fi_model::Checksum::Absent;
    let figures = Texts::new("en-US").figures(&report);
    for name in ["Cutoff frequency", "Codec framing", "High-frequency holes"] {
        let found = figures.iter().find(|(n, _)| n == name).unwrap();
        assert_eq!(found.1, "not examined", "{name}");
    }
    let found = figures.iter().find(|(n, _)| n == "Checksum").unwrap();
    assert_eq!(found.1, "could not be compared");
}

#[test]
fn places_worth_a_listen_do_not_change_the_result() {
    use fi_model::{Damage, Marks};
    let at = |second: u64| FrameRange {
        start: second * RATE,
        end: second * RATE + 1,
    };
    let mut report = report();
    report.damage = Some(Damage {
        clicks: Marks {
            ranges: vec![at(5), at(65), at(65)],
            total: 3,
        },
        dropouts: Marks {
            ranges: vec![at(7)],
            total: 9,
        },
        ..Damage::default()
    });
    let said = Texts::new("en-US").explain(&report);
    assert_eq!(said.headline, "No indications");
    assert!(said.evidence.is_empty());
    let texts: Vec<&str> = said.listen.iter().map(|e| e.text.as_str()).collect();
    assert!(texts[0].contains("9 times. So many"), "{texts:?}");
    assert!(said.listen[0].ranges.is_empty());
    assert!(texts[1].contains("3 clicks: 0:05, 1:05."), "{texts:?}");
    assert_eq!(said.listen[1].ranges.len(), 3);
    assert!(
        said.summary[0].contains("worth a listen"),
        "{:?}",
        said.summary
    );
}

fn dsd(rate: u32) -> Report {
    let mut report = report();
    report.info = StreamInfo {
        codec: Codec::Dsd { rate },
        sample_rate: 88_200,
        channels: 2,
        format: None,
        declared_frames: Some(200 * 88_200),
    };
    report.bits = None;
    report.limits = vec![Limit::DsdNoise, Limit::DsdSource];
    report
}

#[test]
fn formats_are_named_as_they_are_known() {
    let texts = Texts::new("en-US");
    let name = |codec, format| {
        texts.format(&StreamInfo {
            codec,
            format,
            ..report().info
        })
    };
    let bits = |bits| Some(SampleFormat::Int { bits });
    assert_eq!(
        name(Codec::WavPack, bits(16)),
        "WavPack · 44.1 kHz · 16 bits"
    );
    assert_eq!(
        name(Codec::MonkeysAudio, bits(24)),
        "Monkey's Audio · 44.1 kHz · 24 bits"
    );
    assert_eq!(name(Codec::Opus, None), "Opus · 44.1 kHz");
    for (rate, name) in [
        (2_822_400, "DSD64 · 2.8 MHz"),
        (3_072_000, "DSD64 · 3.1 MHz"),
        (5_644_800, "DSD128 · 5.6 MHz"),
        (22_579_200, "DSD512 · 22.6 MHz"),
    ] {
        assert_eq!(texts.format(&dsd(rate).info), name);
    }
}

#[test]
fn dsd_made_from_pcm_is_told_in_its_own_words() {
    let mut report = dsd(2_822_400);
    report.wall = Some(RateWall {
        source_rate: 44_100,
        empty_above: false,
        share: Share { parts: 18, of: 20 },
        ranges: ranges(0..18),
    });
    report.upsampled = Level::Suspicious;
    report.headline = Headline::Suspicious;
    let said = english(&report);
    let all = everything(&said);
    assert!(
        all.contains("made at 44.1 kHz and converted to DSD"),
        "{all}"
    );
    assert!(all.contains("Many SACDs"), "{all}");
    assert!(all.contains("noise"), "{all}");
    assert!(!all.contains("88.2") && !all.contains("raised"), "{all}");
}
