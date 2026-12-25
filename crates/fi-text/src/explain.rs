//! From a report to sentences.

use fi_analysis::{Limit, Report};
use fi_decode::{OpenError, Variant};
use fi_model::{
    CALIBRATION, Checksum, Codec, CodecFamily, DecodeFault, Finding, FrameRange, Headline,
    Integrity, Level, Reason, SampleFormat, Share,
};

use crate::Texts;
use crate::Value::{Count, Text};

/// The faults listed one by one; the rest are counted.
const FAULTS_LISTED: usize = 5;

/// A result, explained (spec §4.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    /// The result in a word or two.
    pub headline: String,
    /// What was found, a sentence for each question that has something to
    /// say.
    pub summary: Vec<String>,
    pub evidence: Vec<Evidence>,
    /// Places worth a listen: they may be damage, and do not change the
    /// result.
    pub listen: Vec<Evidence>,
    /// How it was mastered: its usual figures first. It does not change the
    /// result either.
    pub mastering: Vec<Evidence>,
    /// What else could explain it.
    pub alternatives: Vec<String>,
    /// What can be done.
    pub advice: Vec<String>,
    /// What the result cannot rule out.
    pub limits: Vec<String>,
    /// How the same result behaved with recordings of proven origin.
    pub calibration: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub text: String,
    /// Where it is in the track; empty when it is everywhere or nowhere in
    /// particular.
    pub ranges: Vec<FrameRange>,
    /// The frequency it is about, if there is one.
    pub hz: Option<u32>,
}

impl Texts {
    pub fn explain(&self, report: &Report) -> Explanation {
        let mut out = Explanation {
            headline: self.headline(report),
            summary: Vec::new(),
            evidence: Vec::new(),
            listen: Vec::new(),
            mastering: self.mastering(report),
            alternatives: Vec::new(),
            advice: Vec::new(),
            limits: Vec::new(),
            calibration: Vec::new(),
        };
        self.damage(report, &mut out);
        self.lossy(report, &mut out);
        self.upsampling(report, &mut out);
        self.padding(report, &mut out);
        self.listen(report, &mut out);
        if out.summary.is_empty() {
            let has_places = out.listen.iter().any(|found| !found.ranges.is_empty());
            let summary = if has_places {
                "summary-worth-a-listen"
            } else {
                "summary-no-indications"
            };
            out.summary.push(self.get(summary, &[]));
        }
        if out.advice.is_empty() {
            let advice = match report.headline {
                Headline::NotAssessed if !is_lossy_format(report) => "advice-other-check",
                _ => "advice-nothing",
            };
            out.advice.push(self.get(advice, &[]));
        }
        self.limits(report, &mut out);
        self.calibration(report, &mut out);
        out
    }

    pub fn integrity(&self, report: &Report) -> String {
        let message = match report.integrity {
            Integrity::Intact => "integrity-intact",
            Integrity::Damaged => "integrity-damaged",
            Integrity::CannotBeVerified => "integrity-cannot-be-verified",
        };
        self.get(message, &[])
    }

    /// The same as a sentence. `is_kept` when the file was read another time.
    pub fn integrity_line(&self, report: &Report, is_kept: bool) -> String {
        let message = if is_kept {
            "app-integrity-kept"
        } else {
            "app-integrity"
        };
        self.get(message, &[("result", Text(self.integrity(report)))])
    }

    pub fn error(&self, error: &OpenError) -> String {
        let with = |message, error: String| self.get(message, &[("error", Text(error))]);
        match error {
            OpenError::Io(error) => with("error-io", error.to_string()),
            OpenError::Unsupported => self.get("error-unsupported", &[]),
            OpenError::StereoFlac32 => self.get("error-stereo-flac-32", &[]),
            OpenError::Variant(variant) => {
                let message = match variant {
                    Variant::HybridWavPack => "error-hybrid-wavpack",
                    Variant::MultichannelWavPack => "error-multichannel-wavpack",
                    Variant::DsdWavPack => "error-dsd-wavpack",
                    Variant::CompressedDsd => "error-compressed-dsd",
                    Variant::MultichannelOpus => "error-multichannel-opus",
                    Variant::FloatMonkeysAudio => "error-float-monkeys-audio",
                };
                self.get(message, &[])
            }
            OpenError::NoAudio => self.get("error-no-audio", &[]),
            OpenError::Malformed(error) => with("error-malformed", error.to_string()),
        }
    }

    /// The result in a word or two.
    pub fn headline(&self, report: &Report) -> String {
        let message = match report.headline {
            Headline::Damaged => "headline-damaged",
            Headline::AlmostCertain if report.lossy_origin == Level::AlmostCertain => {
                "headline-lossy"
            }
            Headline::AlmostCertain => "headline-upsampled",
            Headline::Suspicious => "headline-suspicious",
            Headline::NotAssessed => "headline-not-assessed",
            Headline::NoIndications => "headline-no-indications",
        };
        self.get(message, &[])
    }

    fn damage(&self, report: &Report, out: &mut Explanation) {
        if report.integrity != Integrity::Damaged {
            return;
        }
        out.summary.push(self.get("summary-damaged", &[]));
        let outcome = &report.outcome;
        if outcome.checksum == Checksum::Mismatch {
            out.evidence.push(plain(self.get("evidence-checksum", &[])));
        }
        let listed = outcome.faults.iter().take(FAULTS_LISTED);
        out.evidence
            .extend(listed.map(|fault| self.fault(report, fault)));
        let more = outcome.faults.len().saturating_sub(FAULTS_LISTED) as u64;
        let more = more + outcome.faults_omitted;
        if more > 0 {
            let text = self.get("evidence-more-faults", &[("count", Count(more))]);
            out.evidence.push(plain(text));
        }
        out.alternatives.push(self.get("alternative-damaged", &[]));
        out.advice.push(self.get("advice-again", &[]));
    }

    fn fault(&self, report: &Report, fault: &DecodeFault) -> Evidence {
        let rate = report.info.sample_rate;
        let time = |frame: u64| Text(clock(frame, rate));
        let lengths = |expected: u64, decoded: u64| {
            [("expected", time(expected)), ("decoded", time(decoded))]
        };
        // Under a second, both times could look the same: say how much.
        let short = |frames: u64| {
            let ms = (u128::from(frames) * 1000).div_ceil(u128::from(rate.max(1)));
            (ms < 1000).then_some(("ms", Count(ms as u64)))
        };
        match *fault {
            DecodeFault::Gap(range) if let Some(ms) = short(range.end - range.start) => Evidence {
                text: self.get("evidence-gap-short", &[ms, ("at", time(range.start))]),
                ranges: vec![range],
                hz: None,
            },
            DecodeFault::Truncated { expected, decoded }
                if let Some(ms) = short(expected.saturating_sub(decoded)) =>
            {
                plain(self.get("evidence-truncated-short", &[ms]))
            }
            DecodeFault::Incomplete { expected, decoded }
                if let Some(ms) = short(expected.saturating_sub(decoded)) =>
            {
                plain(self.get("evidence-incomplete-short", &[ms]))
            }
            DecodeFault::Gap(range) => Evidence {
                text: self.get(
                    "evidence-gap",
                    &[("from", time(range.start)), ("to", time(range.end))],
                ),
                ranges: vec![range],
                hz: None,
            },
            DecodeFault::CorruptPacket { at } => Evidence {
                text: self.get("evidence-corrupt", &[("at", time(at))]),
                ranges: vec![FrameRange {
                    start: at,
                    end: at + 1,
                }],
                hz: None,
            },
            DecodeFault::Truncated { expected, decoded } => {
                plain(self.get("evidence-truncated", &lengths(expected, decoded)))
            }
            DecodeFault::Incomplete { expected, decoded } => {
                plain(self.get("evidence-incomplete", &lengths(expected, decoded)))
            }
            DecodeFault::NonFinite { first_at, count } => plain(self.get(
                "evidence-non-finite",
                &[("count", Count(count)), ("at", time(first_at))],
            )),
        }
    }

    fn lossy(&self, report: &Report, out: &mut Explanation) {
        let evidence = &report.lossy;
        let summary = match report.lossy_origin {
            Level::AlmostCertain => {
                let family = evidence.framing.as_ref().map(|f| codec(f.family));
                let codec = Text(family.unwrap_or_default().to_owned());
                self.get("summary-lossy-almost-certain", &[("codec", codec)])
            }
            Level::Suspicious => self.get("summary-lossy-suspicious", &[]),
            Level::NotAssessed(_) if is_lossy_format(report) => {
                self.get("summary-lossy-format", &[])
            }
            Level::NotAssessed(reason) => self.not_assessed("summary-not-assessed-lossy", reason),
            // Another check could not be done: say that this one was.
            Level::NoIndications if report.headline == Headline::NotAssessed => {
                self.get("summary-lossy-clean", &[])
            }
            Level::NoIndications => return,
        };
        out.summary.push(summary);
        if let Some(cutoff) = &evidence.cutoff {
            let khz = self.tenths(cutoff.hz);
            let found = self.get("evidence-cutoff", &[("khz", Text(khz))]);
            out.evidence.push(self.shared(
                report,
                found,
                cutoff.share,
                &cutoff.ranges,
                Some(cutoff.hz),
            ));
            out.alternatives.push(self.get("alternative-cutoff", &[]));
        }
        if let Some(framing) = &evidence.framing {
            let codec = Text(codec(framing.family).to_owned());
            let message = match report.lossy_origin {
                Level::AlmostCertain => "evidence-framing-certain",
                _ => "evidence-framing",
            };
            let found = self.get(message, &[("codec", codec)]);
            out.evidence
                .push(self.shared(report, found, framing.share, &framing.ranges, None));
            out.alternatives.push(self.get("alternative-framing", &[]));
        }
        if let Some(holes) = &evidence.holes {
            let khz = self.tenths(holes.from_hz);
            let found = self.get("evidence-holes", &[("khz", Text(khz))]);
            out.evidence.push(self.shared(
                report,
                found,
                holes.share,
                &holes.ranges,
                Some(holes.from_hz),
            ));
            out.alternatives.push(self.get("alternative-holes", &[]));
        }
        if matches!(
            report.lossy_origin,
            Level::AlmostCertain | Level::Suspicious
        ) {
            out.advice.push(self.get("advice-compare", &[]));
            out.advice.push(self.get("advice-ask", &[]));
        }
    }

    fn upsampling(&self, report: &Report, out: &mut Explanation) {
        // Most files are at a rate that nothing is raised to: no news.
        if let Level::NotAssessed(reason) = report.upsampled
            && !matches!(reason, Reason::RateTooLow | Reason::LossyFormat)
        {
            let text = self.not_assessed("summary-not-assessed-upsampled", reason);
            out.summary.push(text);
        }
        let Some(wall) = &report.wall else {
            return;
        };
        let source = Text(self.khz(wall.source_rate));
        let rates = [
            ("source", source.clone()),
            ("rate", Text(self.khz(report.info.sample_rate))),
        ];
        let is_dsd = matches!(report.info.codec, Codec::Dsd { .. });
        let message = match report.upsampled {
            Level::AlmostCertain | Level::Suspicious if is_dsd => Some("summary-dsd-from-pcm"),
            Level::AlmostCertain => Some("summary-upsampled-almost-certain"),
            Level::Suspicious => Some("summary-upsampled-suspicious"),
            Level::NoIndications | Level::NotAssessed(_) => None,
        };
        if let Some(message) = message {
            out.summary.push(self.get(message, &rates));
            // A damaged file does need a replacement, and sound above the wall
            // is something that the lower rate would not hold.
            if wall.empty_above && report.integrity != Integrity::Damaged {
                out.advice.push(self.get("advice-original-rate", &[]));
            } else if out.advice.is_empty() {
                out.advice.push(self.get("advice-compare", &[]));
            }
        }
        let message = if is_dsd {
            "evidence-dsd-wall"
        } else if wall.empty_above {
            "evidence-wall-empty"
        } else {
            "evidence-wall"
        };
        let found = self.get(message, &[("source", source)]);
        out.evidence.push(self.shared(
            report,
            found,
            wall.share,
            &wall.ranges,
            Some(wall.source_rate / 2),
        ));
        let alternative = if is_dsd {
            "alternative-dsd-wall"
        } else {
            "alternative-wall"
        };
        out.alternatives.push(self.get(alternative, &[]));
    }

    /// Damage in the sound itself (phase 2 design, §4).
    fn listen(&self, report: &Report, out: &mut Explanation) {
        let Some(damage) = &report.damage else {
            return;
        };
        for (found, places, habit) in [
            (
                damage.dropouts(),
                "listen-dropouts",
                "listen-dropouts-habit",
            ),
            (damage.stuck(), "listen-stuck", "listen-stuck-habit"),
            (damage.clicks(), "listen-clicks", "listen-clicks-habit"),
        ] {
            match found {
                Finding::None => {}
                Finding::Habit(total) => {
                    let count = [("count", Count(u64::from(total)))];
                    out.listen.push(plain(self.get(habit, &count)));
                }
                Finding::Places(marks) => {
                    let rate = report.info.sample_rate;
                    let mut times: Vec<String> = Vec::new();
                    for range in &marks.ranges {
                        let time = clock(range.start, rate);
                        if times.last() != Some(&time) {
                            times.push(time);
                        }
                    }
                    let values = [
                        ("count", Count(u64::from(marks.total))),
                        ("times", Text(times.join(", "))),
                    ];
                    out.listen.push(Evidence {
                        text: self.get(places, &values),
                        ranges: marks.ranges.clone(),
                        hz: None,
                    });
                }
            }
        }
    }

    fn padding(&self, report: &Report, out: &mut Explanation) {
        let Some(bits) = report.bits.filter(|bits| bits.used < bits.stated) else {
            return;
        };
        let count = |bits: u8| Count(u64::from(bits));
        let values = [("used", count(bits.used)), ("stated", count(bits.stated))];
        out.summary.push(self.get("summary-padded", &values));
        let unused = [("unused", count(bits.stated - bits.used))];
        out.evidence
            .push(plain(self.get("evidence-padded", &unused)));
        let alternative = match (bits.used, bits.stated) {
            (16, 17..) => "alternative-padded-16",
            _ => "alternative-padded",
        };
        out.alternatives.push(self.get(alternative, &values));
        if out.advice.is_empty() {
            out.advice.push(self.get("advice-nothing", &[]));
        }
    }

    fn limits(&self, report: &Report, out: &mut Explanation) {
        let examined = if report.info.sample_rate > fi_analysis::FramingDetector::MAX_RATE {
            report.coverage.cutoff
        } else {
            report.coverage.framing
        };
        let assessed = !matches!(report.lossy_origin, Level::NotAssessed(_));
        if assessed && examined.parts < examined.of {
            let values = [
                ("parts", Count(examined.parts.into())),
                ("of", Count(examined.of.into())),
            ];
            out.limits.push(self.get("limit-coverage", &values));
        }
        out.limits.extend(report.limits.iter().map(|limit| {
            let message = match limit {
                Limit::HighBitrateLossy => "limit-high-bitrate-lossy",
                Limit::ResampledLossy => "limit-resampled-lossy",
                Limit::NotCoveredCodecs => "limit-not-covered-codecs",
                Limit::FramingNotCovered => "limit-framing-not-covered",
                Limit::HiddenPadding => "limit-hidden-padding",
                Limit::GentleUpsampling => "limit-gentle-upsampling",
                Limit::DsdNoise => "limit-dsd-noise",
                Limit::DsdSource => "limit-dsd-source",
            };
            self.get(message, &[])
        }));
        match report.integrity {
            Integrity::Intact => out.limits.push(self.get("limit-intact", &[])),
            Integrity::CannotBeVerified => {
                out.limits.push(self.get("limit-cannot-be-verified", &[]));
            }
            Integrity::Damaged => {}
        }
    }

    /// How often genuine recordings gave the same result (spec §4.3).
    fn calibration(&self, report: &Report, out: &mut Explanation) {
        let count = match report.lossy_origin {
            Level::AlmostCertain => Some(CALIBRATION.lossy_almost_certain),
            Level::Suspicious => Some(CALIBRATION.lossy_suspicious),
            Level::NoIndications | Level::NotAssessed(_) => None,
        };
        if let Some(count) = count {
            let values = [
                ("count", Count(count.into())),
                ("tracks", Count(CALIBRATION.genuine_tracks.into())),
                ("albums", Count(CALIBRATION.genuine_albums.into())),
            ];
            // What the genuine recordings of the calibration were.
            let tested = report.info.sample_rate == 44_100
                && report.info.format == Some(SampleFormat::Int { bits: 16 });
            if tested {
                out.calibration.push(self.get("calibration-lossy", &values));
                if report.lossy.cutoff.is_some() && report.lossy.framing.is_none() {
                    out.calibration.push(self.get("calibration-filtered", &[]));
                }
                out.calibration
                    .push(self.get("calibration-one-artist", &[]));
            } else {
                out.calibration
                    .push(self.get("calibration-other-format", &[]));
            }
        }
        if matches!(report.upsampled, Level::AlmostCertain | Level::Suspicious) {
            out.calibration.push(self.get("calibration-upsampled", &[]));
        }
    }

    fn not_assessed(&self, message: &str, reason: Reason) -> String {
        let reason = match reason {
            // A format known to be lossy is said in another way.
            Reason::LossyFormat => "reason-unknown-format",
            Reason::TooShort => "reason-too-short",
            Reason::TooQuiet => "reason-too-quiet",
            Reason::NoHighSound => "reason-no-high-sound",
            Reason::Repeating => "reason-repeating",
            Reason::TooDamaged => "reason-too-damaged",
            Reason::RateNotCovered => "reason-rate-not-covered",
            Reason::RateTooLow => "reason-rate-too-low",
        };
        self.get(message, &[("reason", Text(self.get(reason, &[])))])
    }

    /// What was found, in how many parts, and where.
    fn shared(
        &self,
        report: &Report,
        found: String,
        share: Share,
        ranges: &[FrameRange],
        hz: Option<u32>,
    ) -> Evidence {
        let rate = report.info.sample_rate;
        let percent = 100.0 * f64::from(share.parts) / f64::from(share.of.max(1));
        let mut values = vec![
            ("parts", Count(share.parts.into())),
            ("of", Count(share.of.into())),
            // Never 100 % when a part is missing.
            ("percent", Count(percent as u64)),
        ];
        // Nine parts in ten are the whole track to a listener. They are counted
        // out of all: a part that could not be analysed showed nothing.
        let all = report.coverage.cutoff.of.max(share.of);
        let message = if 10 * u64::from(share.parts) >= 9 * u64::from(all) {
            "share-throughout"
        } else {
            let from = ranges.iter().map(|r| r.start).min().unwrap_or(0);
            let to = ranges.iter().map(|r| r.end).max().unwrap_or(0);
            values.push(("from", Text(clock(from, rate))));
            // Up to the second in which it ends.
            let end = to.div_ceil(u64::from(rate.max(1)));
            values.push(("to", Text(clock(end, 1))));
            "share-between"
        };
        Evidence {
            text: format!("{found} {}", self.get(message, &values)),
            hz,
            ranges: ranges.to_vec(),
        }
    }

    /// A frequency in kHz, always with one decimal.
    pub(crate) fn tenths(&self, hz: u32) -> String {
        let point = self.get("decimal-separator", &[]);
        format!("{:.1}", f64::from(hz) / 1000.0).replace('.', &point)
    }

    /// A sample rate in kHz, as it is usually written: 44.1, 96.
    pub fn khz(&self, rate: u32) -> String {
        let point = self.get("decimal-separator", &[]);
        (f64::from(rate) / 1000.0).to_string().replace('.', &point)
    }
}

/// Whether the file is an MP3, an AAC or the like, and not just unknown.
fn is_lossy_format(report: &Report) -> bool {
    report.lossy_origin == Level::NotAssessed(Reason::LossyFormat)
        && !matches!(report.info.codec, Codec::Other(_))
}

fn plain(text: String) -> Evidence {
    Evidence {
        text,
        hz: None,
        ranges: Vec::new(),
    }
}

pub(crate) fn codec(family: CodecFamily) -> &'static str {
    match family {
        CodecFamily::Mp3 => "MP3",
        CodecFamily::Aac => "AAC",
        CodecFamily::Vorbis => "Vorbis",
    }
}

/// A position as minutes and seconds, or hours.
pub(crate) fn clock(frame: u64, rate: u32) -> String {
    let seconds = frame / u64::from(rate.max(1));
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}
