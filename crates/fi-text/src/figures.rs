//! The figures behind a result.

use fi_analysis::Report;
use fi_model::{Checksum, Codec, Level, SampleFormat, Share, StreamInfo};

use crate::Texts;
use crate::Value::{Count, Text};
use crate::explain::{clock, codec};

impl Texts {
    /// The format of a file: `FLAC · 44.1 kHz · 16 bits`.
    pub fn format(&self, info: &StreamInfo) -> String {
        let name = match &info.codec {
            Codec::Flac => "FLAC".to_owned(),
            Codec::Alac => "ALAC".to_owned(),
            Codec::Pcm => self.get("format-pcm", &[]),
            Codec::WavPack => "WavPack".to_owned(),
            Codec::MonkeysAudio => "Monkey's Audio".to_owned(),
            Codec::Dsd { rate } => return self.dsd(*rate),
            Codec::Mp3 => "MP3".to_owned(),
            Codec::Aac => "AAC".to_owned(),
            Codec::Vorbis => "Vorbis".to_owned(),
            Codec::Opus => "Opus".to_owned(),
            Codec::Other(name) => name.clone(),
        };
        let rate = format!("{} kHz", self.khz(info.sample_rate));
        let depth = info.format.map(|format| match format {
            SampleFormat::Int { bits } => self.get("format-bits", &[("count", Count(bits.into()))]),
            SampleFormat::Float => self.get("format-float", &[]),
        });
        let parts: Vec<String> = [Some(name), Some(rate), depth]
            .into_iter()
            .flatten()
            .collect();
        parts.join(" · ")
    }

    /// `DSD64 · 2.8 MHz`: how many times faster than a CD.
    fn dsd(&self, rate: u32) -> String {
        let base = if rate.is_multiple_of(48_000) {
            48_000
        } else {
            44_100
        };
        let mhz = self.decimal(rate as f32 / 1e6, 1);
        format!("DSD{} · {mhz} MHz", rate / base)
    }

    /// A place in a spectrogram: `1:23.4 · 16.0 kHz · -62 dBFS`.
    pub fn readout(&self, frame: u64, rate: u32, hz: f32, db: f32) -> String {
        let tenth = frame * 10 / u64::from(rate.max(1)) % 10;
        let point = self.get("decimal-separator", &[]);
        let values = [
            (
                "time",
                Text(format!("{}{point}{tenth}", clock(frame, rate))),
            ),
            ("khz", Text(self.tenths(hz.max(0.0) as u32))),
            ("db", Text(format!("{db:.0}").replace('-', "−"))),
        ];
        self.get("app-readout", &values)
    }

    /// A time on an axis whose marks are `step` seconds apart.
    pub fn time(&self, seconds: f64, step: f64) -> String {
        // Rounded to what is written, since sums of steps are not exact.
        let digits: u32 = match step {
            1.0.. => 0,
            0.1.. => 1,
            _ => 2,
        };
        let parts = 10u64.pow(digits);
        let all = (seconds.max(0.0) * parts as f64).round() as u64;
        let whole = clock(all / parts, 1);
        if digits == 0 {
            return whole;
        }
        let point = self.get("decimal-separator", &[]);
        format!(
            "{whole}{point}{:0width$}",
            all % parts,
            width = digits as usize
        )
    }

    /// Every figure of a report, by name.
    pub fn figures(&self, report: &Report) -> Vec<(String, String)> {
        let text = |message| self.get(message, &[]);
        let point = text("decimal-separator");
        let share = |share: Share| {
            let values = [
                ("parts", Count(share.parts.into())),
                ("of", Count(share.of.into())),
            ];
            self.get("value-of", &values)
        };
        let frames = report.info.declared_frames.unwrap_or(0);
        let frames = frames.max(report.outcome.decoded_frames);
        let checksum = match report.outcome.checksum {
            Checksum::Match => "value-checksum-match",
            Checksum::Mismatch => "value-checksum-mismatch",
            _ => "value-checksum-missing",
        };
        let mut figures = vec![
            ("figure-length", clock(frames, report.info.sample_rate)),
            ("figure-checksum", text(checksum)),
        ];
        // Nothing is looked for in a lossy file.
        if report.info.codec.is_lossless() == Some(true) {
            // Never "not found" for what no part could be examined for.
            let coverage = &report.coverage;
            let none = |examined: Share| {
                let message = match examined.parts {
                    0 => "figure-not-examined",
                    _ => "figure-none",
                };
                text(message)
            };
            let lossy = &report.lossy;
            let cutoff = lossy.cutoff.as_ref().map(|cutoff| {
                let db = Text(format!("{:.0}", cutoff.drop_db));
                let khz = Text(self.tenths(cutoff.hz));
                self.get("value-cutoff", &[("khz", khz), ("db", db)])
            });
            let framing = lossy.framing.as_ref().map(|framing| {
                let score = format!("{:.1}", framing.score).replace('.', &point);
                let codec = Text(codec(framing.family).to_owned());
                self.get("value-framing", &[("codec", codec), ("score", Text(score))])
            });
            let from = |khz| self.get("value-from", &[("khz", Text(khz))]);
            let holes = lossy.holes.as_ref().map(|h| from(self.tenths(h.from_hz)));
            let wall = report.wall.as_ref().map(|w| from(self.khz(w.source_rate)));
            let no_wall = match report.upsampled {
                Level::NotAssessed(_) => text("figure-not-examined"),
                _ => none(coverage.upsampling),
            };
            figures.extend([
                (
                    "figure-cutoff",
                    cutoff.unwrap_or_else(|| none(coverage.cutoff)),
                ),
                (
                    "figure-framing",
                    framing.unwrap_or_else(|| none(coverage.framing)),
                ),
                (
                    "figure-holes",
                    holes.unwrap_or_else(|| none(coverage.holes)),
                ),
                ("figure-wall", wall.unwrap_or(no_wall)),
            ]);
            if let Some(bits) = report.bits {
                let bits = Share {
                    parts: bits.used.into(),
                    of: bits.stated.into(),
                };
                figures.push(("figure-bits", share(bits)));
            }
            figures.extend([
                ("figure-framing-parts", share(report.coverage.framing)),
                ("figure-cutoff-parts", share(report.coverage.cutoff)),
                ("figure-thresholds", report.thresholds_version.to_string()),
            ]);
        }
        figures.extend(self.mastering_figures(report));
        figures
            .into_iter()
            .map(|(name, value)| (text(name), value))
            .collect()
    }
}
