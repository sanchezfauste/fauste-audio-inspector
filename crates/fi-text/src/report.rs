//! A result as a text to keep or to send: what the window and the command
//! say, with its limits.

use fi_album::{Album, AlbumTrack};
use fi_analysis::Report;

use crate::{Evidence, Explanation, Texts, Value};

/// A text that is safe to print: a name can hold sequences that command the
/// terminal, or that turn the text around.
pub fn printable(text: &str) -> String {
    let harmful = |c: char| {
        c.is_control()
            || matches!(c, '\u{61c}' | '\u{2028}' | '\u{2029}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    text.chars()
        .map(|c| if harmful(c) { '\u{fffd}' } else { c })
        .collect()
}

impl Texts {
    /// The parts of an explanation after its summary, each with its heading.
    pub fn sections(&self, explanation: &Explanation) -> Vec<(String, Vec<String>)> {
        let texts = |found: &[Evidence]| found.iter().map(|e| e.text.clone()).collect();
        let parts: [(&str, Vec<String>); 7] = [
            ("heading-why", texts(&explanation.evidence)),
            ("heading-alternatives", explanation.alternatives.clone()),
            ("heading-listen", texts(&explanation.listen)),
            ("heading-mastering", texts(&explanation.mastering)),
            ("heading-advice", explanation.advice.clone()),
            ("heading-limits", explanation.limits.clone()),
            ("heading-calibration", explanation.calibration.clone()),
        ];
        let said = parts.into_iter().filter(|(_, lines)| !lines.is_empty());
        said.map(|(heading, lines)| (self.get(heading, &[]), lines))
            .collect()
    }

    /// Everything about a track, and what was found about its album. `name` is
    /// that of its file. `is_kept` when the result is from another time.
    pub fn track_report(
        &self,
        name: &str,
        report: &Report,
        is_kept: bool,
        album: Option<&Album>,
    ) -> String {
        let mut out = Vec::new();
        self.track(name, report, is_kept, album, &mut out);
        self.signed(out)
    }

    /// Everything about an album and each of its tracks. `name` is that of
    /// its folder.
    pub fn album_report(&self, name: &str, album: &Album) -> String {
        let mut out = vec![printable(name)];
        if let Some(said) = self.explain_album(album) {
            out.extend([String::new(), printable(&said.headline)]);
            let lines = said.lines.iter().chain(&said.notes);
            out.extend(lines.map(|line| printable(line)));
        }
        if let Some(mastering) = self.album_mastering(album) {
            out.extend([String::new(), mastering]);
        }
        out.push(String::new());
        let name = |track: &AlbumTrack| {
            let name = track.path.file_name().unwrap_or_default();
            printable(&name.to_string_lossy())
        };
        for track in &album.tracks {
            let result = match &track.report {
                Some(report) => self.headline(report),
                None => self.get("cli-not-analysed", &[]),
            };
            out.push(format!("- {}: {result}", name(track)));
        }
        for track in &album.tracks {
            if let Some(report) = &track.report {
                out.extend([String::new(), "-".repeat(60), String::new()]);
                self.track(&name(track), report, track.is_kept, None, &mut out);
            }
        }
        self.signed(out)
    }

    fn track(
        &self,
        name: &str,
        report: &Report,
        is_kept: bool,
        album: Option<&Album>,
        out: &mut Vec<String>,
    ) {
        let explanation = self.explain(report);
        out.extend([
            printable(name),
            printable(&self.format(&report.info)),
            String::new(),
            explanation.headline.clone(),
            self.integrity_line(report, is_kept),
        ]);
        out.extend(explanation.summary.iter().cloned());
        let of_album = album.and_then(|album| {
            let said = self.explain_album(album);
            let mut lines = Vec::new();
            if let Some(said) = said {
                lines.push(said.headline);
                lines.extend(said.lines);
                lines.extend(said.notes);
            }
            lines.extend(self.album_mastering(album));
            let heading = self.get("heading-album", &[]);
            (!lines.is_empty()).then_some((heading, lines))
        });
        let figures = self.figures(report).into_iter();
        let figures = figures.map(|(name, value)| format!("{name}: {value}"));
        let figures = (self.get("heading-figures", &[]), figures.collect());
        let sections = self.sections(&explanation).into_iter();
        for (heading, lines) in sections.chain(of_album).chain([figures]) {
            out.extend([String::new(), heading]);
            out.extend(lines.iter().map(|line| format!("- {}", printable(line))));
        }
    }

    /// With what made it below.
    fn signed(&self, mut lines: Vec<String>) -> String {
        lines.extend([String::new(), self.signature()]);
        lines.join("\n") + "\n"
    }

    /// What every saved result ends with: that it is evidence, and which
    /// version of the program found it.
    pub fn signature(&self) -> String {
        let version = Value::Text(env!("CARGO_PKG_VERSION").to_owned());
        self.get("report-signature", &[("version", version)])
    }
}
