//! From an album to sentences.

use std::path::Path;

use fi_album::{Album, Checked, Odd, PaperError};
use fi_model::{Comparison, RipVerdict};

use crate::Texts;
use crate::Value::{Count, Text};

/// What was found about a folder as a whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumExplanation {
    /// The result in a few words.
    pub headline: String,
    /// What each paper says about the audio, and the tracks that are not like
    /// the rest.
    pub lines: Vec<String>,
    /// What to make of it.
    pub notes: Vec<String>,
}

/// From the one that says least to the one that says most.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Result {
    CutAtEnd,
    NotAlike,
    Nothing,
    FilesMatch,
    FilesDiffer,
    AudioMatchesInPart,
    AudioMatches,
    AudioDiffers,
}

impl Texts {
    /// `None` when there is nothing to say: no paper, and all tracks alike.
    pub fn explain_album(&self, album: &Album) -> Option<AlbumExplanation> {
        let mut lines = Vec::new();
        let mut worst = None;
        for paper in &album.papers {
            worst = worst.max(Some(kind(paper)));
            self.paper(album, paper, &mut lines);
        }
        for (odd, tracks) in &album.coherence.odd {
            worst = worst.max(Some(Result::NotAlike));
            let message = match odd {
                Odd::Codec => "album-odd-format",
                Odd::SampleRate => "album-odd-rate",
                Odd::Bits => "album-odd-bits",
                Odd::LossyOrigin => "album-odd-lossy",
            };
            lines.push(self.get(message, &[("tracks", Text(names(album, tracks)))]));
        }
        if !album.cut_at_end.is_empty() {
            worst = worst.max(Some(Result::CutAtEnd));
            let tracks = Text(names(album, &album.cut_at_end));
            lines.push(self.get("album-cut-at-end", &[("tracks", tracks)]));
        }
        let (headline, note) = match worst? {
            Result::AudioDiffers => ("album-differs", Some("album-differs-note")),
            Result::AudioMatches => ("album-matches", Some("album-matches-note")),
            Result::AudioMatchesInPart => ("album-matches-in-part", None),
            Result::FilesDiffer => ("album-files-differ", Some("album-files-differ-note")),
            Result::FilesMatch => ("album-matches", None),
            Result::Nothing => ("album-nothing", None),
            Result::CutAtEnd => ("album-cut", None),
            Result::NotAlike => ("album-not-alike", None),
        };
        Some(AlbumExplanation {
            headline: self.get(headline, &[]),
            lines,
            notes: note.map(|note| self.get(note, &[])).into_iter().collect(),
        })
    }

    fn paper(&self, album: &Album, paper: &Checked, lines: &mut Vec<String>) {
        let name = ("paper", Text(file_name(&paper.path)));
        let result = match &paper.result {
            Ok(result) => result,
            Err(error) => {
                let message = match error {
                    PaperError::TooLarge => "album-paper-too-large",
                    PaperError::Io(_) | PaperError::NotText | PaperError::NoSums => {
                        "album-paper-unreadable"
                    }
                };
                lines.push(self.get(message, &[name]));
                return;
            }
        };
        let of_files = paper.is_of_files;
        let matched = result.matched.len();
        let total = matched + result.differing.len() + result.missing.len();
        let count = ("count", Count(matched as u64));
        let total = |name| [name, count.clone(), ("total", Count(total as u64))];
        let is_whole = result.missing.is_empty();
        let differing = ("tracks", Text(names(album, &result.differing)));
        let mut line = match result.verdict {
            RipVerdict::Matches if of_files => {
                self.get("album-files-match-line", &[name, count.clone()])
            }
            RipVerdict::Matches if is_whole => self.get("album-matches-line", &[name, count]),
            RipVerdict::Matches => self.get("album-matches-part-line", &total(name)),
            RipVerdict::Differs | RipVerdict::OtherAudio if of_files => {
                self.get("album-files-differ-line", &[name, differing])
            }
            RipVerdict::Differs if matched == 0 => {
                self.get("album-differs-line", &[name, differing])
            }
            RipVerdict::Differs => format!(
                "{} {}",
                self.get("album-differs-line", &[name, differing]),
                self.get("album-differs-rest", &[count]),
            ),
            RipVerdict::NotFound => self.get("album-not-found-line", &[name]),
            RipVerdict::OtherAudio => self.get("album-other-audio-line", &[name]),
            RipVerdict::DiscDiffers => self.get("album-disc-differs-line", &[name]),
            RipVerdict::NothingToCompare if of_files => {
                self.get("album-nothing-files-line", &[name])
            }
            RipVerdict::NothingToCompare => self.get("album-nothing-line", &[name]),
        };
        // One other can be the same person again.
        if let Some(others) = result.confidence.filter(|others| *others > 1)
            && result.verdict == RipVerdict::Matches
        {
            let others = [("count", Count(u64::from(others)))];
            line = format!("{line} {}", self.get("album-others", &others));
        }
        lines.push(line);
        if matches!(result.verdict, RipVerdict::Matches | RipVerdict::Differs) {
            self.uncovered(album, paper, result, lines);
        }
    }

    /// The tracks on one side only.
    fn uncovered(
        &self,
        album: &Album,
        paper: &Checked,
        result: &Comparison,
        lines: &mut Vec<String>,
    ) {
        let name = || ("paper", Text(file_name(&paper.path)));
        if !result.missing.is_empty() {
            let numbers: Vec<String> = result.missing.iter().map(u32::to_string).collect();
            let values = [
                name(),
                ("count", Count(numbers.len() as u64)),
                ("tracks", Text(numbers.join(", "))),
            ];
            let message = if paper.is_of_files {
                "album-missing-files"
            } else {
                "album-missing"
            };
            lines.push(self.get(message, &values));
        }
        for (message, tracks) in [
            ("album-ends-unknown", &result.ends_unknown),
            ("album-extra", &result.extra),
            ("album-not-compared", &result.not_compared),
        ] {
            if !tracks.is_empty() {
                let tracks = ("tracks", Text(names(album, tracks)));
                lines.push(self.get(message, &[name(), tracks]));
            }
        }
    }
}

fn kind(paper: &Checked) -> Result {
    let Ok(result) = &paper.result else {
        return Result::Nothing;
    };
    match (result.verdict, paper.is_of_files) {
        (RipVerdict::Matches, false) => {
            let parts = [&result.extra, &result.not_compared];
            if result.missing.is_empty() && parts.iter().all(|part| part.is_empty()) {
                Result::AudioMatches
            } else {
                Result::AudioMatchesInPart
            }
        }
        (RipVerdict::Matches, true) => Result::FilesMatch,
        (RipVerdict::NotFound | RipVerdict::DiscDiffers | RipVerdict::NothingToCompare, _) => {
            Result::Nothing
        }
        _ if result.differing.is_empty() => Result::Nothing,
        (_, false) => Result::AudioDiffers,
        (_, true) => Result::FilesDiffer,
    }
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn names(album: &Album, tracks: &[usize]) -> String {
    let tracks = tracks.iter().filter_map(|at| album.tracks.get(*at));
    let names: Vec<String> = tracks.map(|track| file_name(&track.path)).collect();
    names.join(", ")
}
