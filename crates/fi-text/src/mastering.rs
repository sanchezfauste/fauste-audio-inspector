//! How a track was mastered, in words (phase 3 design, §4).

use fi_album::Album;
use fi_analysis::Report;
use fi_model::{Dynamics, FrameRange, Remark};

use crate::Value::{Count, Text};
use crate::explain::clock;
use crate::{Evidence, Texts};

impl Texts {
    /// The usual figures in a line, and what is worth telling.
    pub(crate) fn mastering(&self, report: &Report) -> Vec<Evidence> {
        let mastering = &report.mastering;
        let rate = report.info.sample_rate;
        let line = self.mastering_line(report).map(|text| Evidence {
            text,
            ranges: Vec::new(),
            hz: None,
        });
        let remarks = mastering.remarks().into_iter().map(|remark| {
            let mut values = Vec::new();
            let mut ranges = Vec::new();
            let message = match remark {
                Remark::Silent => "mastering-silent",
                Remark::TooShort => "mastering-too-short",
                Remark::Dynamics(Dynamics::Pushed) => "mastering-pushed",
                Remark::Dynamics(Dynamics::Narrow) => "mastering-narrow",
                Remark::Dynamics(Dynamics::Moderate) => "mastering-moderate",
                Remark::Dynamics(Dynamics::Wide) => "mastering-wide",
                Remark::Clipped => {
                    let marks = &mastering.clipping;
                    let first = marks.ranges.first().map_or(0, |range| range.start);
                    values.push(("count", Count(marks.total.into())));
                    values.push(("at", Text(clock(first, rate))));
                    ranges.clone_from(&marks.ranges);
                    "mastering-clipped"
                }
                Remark::OverLimit(peak) | Remark::SamplesOverLimit(peak) => {
                    values.push(("db", Text(self.decimal(peak.value, 1))));
                    values.push(("at", Text(clock(peak.at, rate))));
                    ranges.push(FrameRange {
                        start: peak.at,
                        end: peak.at + u64::from(rate) / 10,
                    });
                    match remark {
                        Remark::OverLimit(_) => "mastering-over-limit",
                        _ => "mastering-samples-over-limit",
                    }
                }
                Remark::Mono => "mastering-mono",
                Remark::SilentChannel(0) => "mastering-silent-left",
                Remark::SilentChannel(_) => "mastering-silent-right",
                Remark::QuieterChannel { channel, db } => {
                    values.push(("db", Text(self.decimal(db, 1))));
                    match channel {
                        0 => "mastering-quieter-left",
                        _ => "mastering-quieter-right",
                    }
                }
                Remark::Opposite => "mastering-opposite",
                Remark::Offset(offset) => {
                    values.push(("percent", Text(self.decimal(offset * 100.0, 1))));
                    "mastering-offset"
                }
            };
            Evidence {
                text: self.get(message, &values),
                ranges,
                hz: None,
            }
        });
        line.into_iter().chain(remarks).collect()
    }

    /// `DR 9 · −10.2 LUFS · LRA 6.1 LU · −0.1 dBTP`, as far as it is known.
    fn mastering_line(&self, report: &Report) -> Option<String> {
        let mastering = &report.mastering;
        let loudness = mastering.loudness.as_ref();
        let range = loudness.and_then(|loudness| loudness.range);
        let parts = [
            mastering.dr().map(|dr| format!("DR {dr}")),
            loudness.map(|l| format!("{} LUFS", self.decimal(l.integrated, 1))),
            range.map(|range| format!("LRA {} LU", self.decimal(range, 1))),
            mastering
                .true_peak
                .map(|peak| format!("{} dBTP", self.decimal(peak.value, 1))),
        ];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join(" · "))
    }

    /// Every figure of the mastering, by the name of its message.
    pub(crate) fn mastering_figures(&self, report: &Report) -> Vec<(&'static str, String)> {
        let mastering = &report.mastering;
        let rate = report.info.sample_rate;
        let with = |value: f32, unit: &str| format!("{} {unit}", self.decimal(value, 1));
        let at = |value: String, frame: u64| {
            let values = [("value", Text(value)), ("at", Text(clock(frame, rate)))];
            self.get("value-at", &values)
        };
        let loudness = mastering.loudness.as_ref();
        let loudest = loudness.and_then(|loudness| loudness.loudest);
        let peak = mastering.true_peak;
        let plr = loudness.zip(peak);
        let offsets = mastering.offset.iter().map(|v| self.decimal(v * 100.0, 2));
        let offsets: Vec<String> = offsets.collect();
        let clipped = [
            ("count", Count(mastering.clipping.total.into())),
            ("longest", Count(mastering.clipped_longest.into())),
        ];
        let figures = [
            (
                "figure-dr",
                mastering.dynamic_range.map(|v| self.decimal(v, 1)),
            ),
            (
                "figure-loudness",
                loudness.map(|l| with(l.integrated, "LUFS")),
            ),
            (
                "figure-loudest",
                loudest.map(|l| at(with(l.value, "LUFS"), l.at)),
            ),
            (
                "figure-loudness-range",
                loudness.and_then(|l| l.range).map(|v| with(v, "LU")),
            ),
            (
                "figure-true-peak",
                peak.map(|p| at(with(p.value, "dBTP"), p.at)),
            ),
            (
                "figure-sample-peak",
                mastering.sample_peak_db.map(|v| with(v, "dBFS")),
            ),
            (
                "figure-plr",
                plr.map(|(l, p)| with(p.value - l.integrated, "dB")),
            ),
            (
                "figure-clipping",
                mastering
                    .sample_peak_db
                    .map(|_| match mastering.clipping.total {
                        0 => self.get("figure-none", &[]),
                        _ => self.get("value-clipping", &clipped),
                    }),
            ),
            (
                "figure-correlation",
                mastering.correlation.map(|v| self.decimal(v, 2)),
            ),
            (
                "figure-balance",
                mastering.balance_db.map(|v| with(v, "dB")),
            ),
            (
                "figure-offset",
                mastering
                    .sample_peak_db
                    .map(|_| format!("{} %", offsets.join(" % · "))),
            ),
            (
                "figure-quietest",
                mastering.quietest_db.map(|v| with(v, "dBFS")),
            ),
        ];
        let known = figures
            .into_iter()
            .filter_map(|(name, value)| Some((name, value?)));
        known.collect()
    }

    /// The dynamic range of an album and how loud its tracks are. `None`
    /// unless it is known of two tracks at least, and of all.
    pub fn album_mastering(&self, album: &Album) -> Option<String> {
        let of = |track: &fi_album::AlbumTrack| {
            let mastering = &track.report.as_ref()?.mastering;
            Some((mastering.dr()?, mastering.loudness?.integrated))
        };
        let all: Vec<(i32, f32)> = album.tracks.iter().map(of).collect::<Option<_>>()?;
        if all.len() < 2 {
            return None;
        }
        let mean = all.iter().map(|(dr, _)| f64::from(*dr)).sum::<f64>() / all.len() as f64;
        let loudness = || all.iter().map(|(_, loudness)| *loudness);
        let values = [
            ("dr", Text(format!("{}", mean.round()))),
            (
                "low",
                Text(self.decimal(loudness().fold(f32::MAX, f32::min), 1)),
            ),
            (
                "high",
                Text(self.decimal(loudness().fold(f32::MIN, f32::max), 1)),
            ),
        ];
        Some(self.get("album-mastering", &values))
    }

    /// The loudness along a track, for those who do not see its picture.
    pub fn loudness_picture(&self, report: &Report) -> Option<String> {
        let known = || report.mastering.curve.iter().flatten().copied();
        known().next()?;
        let values = [
            (
                "low",
                Text(self.decimal(known().fold(f32::MAX, f32::min), 0)),
            ),
            (
                "high",
                Text(self.decimal(known().fold(f32::MIN, f32::max), 0)),
            ),
        ];
        Some(self.get("app-loudness-picture", &values))
    }

    /// The average spectrum, for those who do not see its picture.
    pub fn spectrum_picture(&self, report: &Report) -> Option<String> {
        let bands = report.mastering.spectrum.iter();
        let top = bands.max_by(|a, b| a.db.total_cmp(&b.db))?;
        let values = [("hz", Text(self.hz(top.hz)))];
        Some(self.get("app-spectrum-picture", &values))
    }

    /// A frequency as it is read: `63 Hz`, `1.3 kHz`.
    pub fn hz(&self, hz: f32) -> String {
        if hz < 1000.0 {
            format!("{:.0} Hz", hz.round())
        } else {
            format!("{} kHz", self.decimal(hz / 1000.0, 1))
        }
    }

    /// A number in the way of the language, with a true minus sign and never
    /// one before zero.
    pub fn decimal(&self, value: f32, digits: usize) -> String {
        let text = format!("{value:.digits$}");
        let is_zero = !text.chars().any(|c| c.is_ascii_digit() && c != '0');
        let text = if is_zero { text.replace('-', "") } else { text };
        let point = self.get("decimal-separator", &[]);
        text.replace('.', &point).replace('-', "−")
    }
}
