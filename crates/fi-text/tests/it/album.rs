use std::path::PathBuf;
use std::sync::Arc;

use fi_album::{Album, AlbumTrack, Checked, Coherence, Odd, PaperError};
use fi_model::{Comparison, RipVerdict};
use fi_text::{AlbumExplanation, LOCALES, Texts};

use crate::explain::report;

pub fn result(verdict: RipVerdict) -> Comparison {
    Comparison {
        verdict,
        ..Comparison::nothing()
    }
}

pub fn album(papers: Vec<Checked>) -> Album {
    let track = |n: usize| AlbumTrack {
        is_kept: false,
        path: PathBuf::from(format!("/music/disc/{n:02}.flac")),
        report: Some(Arc::new(report())),
    };
    Album {
        folder: PathBuf::from("/music/disc"),
        tracks: (1..=12).map(track).collect(),
        papers,
        coherence: Coherence::default(),
        cut_at_end: Vec::new(),
    }
}

pub fn paper(name: &str, result: Comparison) -> Checked {
    Checked {
        path: PathBuf::from(format!("/music/disc/{name}")),
        is_of_files: name.ends_with("md5"),
        result: Ok(result),
    }
}

fn explain(papers: Vec<Checked>) -> AlbumExplanation {
    let texts = Texts::new("en-US");
    texts.explain_album(&album(papers)).unwrap()
}

#[test]
fn an_album_without_anything_to_say_says_nothing() {
    assert!(Texts::new("en-US").explain_album(&album(vec![])).is_none());
}

#[test]
fn a_match_gives_the_others_who_had_it() {
    let matches = Comparison {
        matched: (0..12).collect(),
        confidence: Some(17),
        ..result(RipVerdict::Matches)
    };
    let said = explain(vec![paper("a.log", matches.clone())]);
    assert_eq!(said.headline, "Matches what was recorded");
    assert_eq!(
        said.lines,
        [
            "a.log: the audio of its 12 tracks is exactly what it records. It also records \
             that 17 other rips were the same."
        ]
    );
    // A6: one other is not said.
    let alone = Comparison {
        confidence: Some(1),
        ..matches
    };
    let said = explain(vec![paper("a.log", alone)]);
    assert!(!said.lines[0].contains("other"), "{:?}", said.lines);
}

#[test]
fn what_differs_and_what_is_not_there_is_named() {
    let differs = Comparison {
        matched: (0..9).collect(),
        differing: vec![9, 10],
        missing: vec![13, 14],
        extra: vec![11],
        ..result(RipVerdict::Differs)
    };
    let said = explain(vec![paper("a.log", differs)]);
    assert_eq!(said.headline, "Differs from what was recorded");
    let lines = said.lines.join("\n");
    assert!(lines.contains("In 9 others it is."), "{lines}");
    assert!(
        lines.contains("not what it records in: 10.flac, 11.flac."),
        "{lines}"
    );
    assert!(lines.contains("not here: 13, 14."), "{lines}");
    assert!(lines.contains("says nothing about: 12.flac."), "{lines}");
    assert!(!said.notes.is_empty());
}

#[test]
fn changed_files_are_said_not_to_be_changed_audio() {
    let differs = Comparison {
        differing: (0..12).collect(),
        ..result(RipVerdict::OtherAudio)
    };
    let said = explain(vec![paper("a.md5", differs)]);
    assert_eq!(said.headline, "Files changed since");
    assert!(said.notes[0].contains("tags"), "{:?}", said.notes);
    assert!(!said.lines[0].contains("audio"), "{:?}", said.lines);
}

#[test]
fn the_worst_paper_gives_the_headline() {
    let matches = || paper("a.log", result(RipVerdict::Matches));
    let differs = Comparison {
        differing: vec![1],
        ..result(RipVerdict::Differs)
    };
    let nothing = || paper("b.log", result(RipVerdict::NothingToCompare));
    let headline = |papers| explain(papers).headline;
    assert_eq!(
        headline(vec![matches(), paper("b.log", differs)]),
        "Differs from what was recorded"
    );
    assert_eq!(
        headline(vec![nothing(), matches()]),
        "Matches what was recorded"
    );
    assert_eq!(headline(vec![nothing()]), "Nothing to compare");
    // The log of another disc of the same set accuses nothing here.
    let other = paper("c.log", result(RipVerdict::OtherAudio));
    assert_eq!(
        headline(vec![matches(), other]),
        "Matches what was recorded"
    );
}

#[test]
fn every_case_has_its_words_in_every_language() {
    let verdicts = [
        RipVerdict::Matches,
        RipVerdict::Differs,
        RipVerdict::OtherAudio,
        RipVerdict::NotFound,
        RipVerdict::DiscDiffers,
        RipVerdict::NothingToCompare,
    ];
    let odd = [Odd::Codec, Odd::SampleRate, Odd::Bits, Odd::LossyOrigin];
    for locale in LOCALES {
        for name in ["a.log", "a.md5"] {
            for verdict in verdicts {
                let full = Comparison {
                    verdict,
                    matched: vec![0],
                    differing: vec![1],
                    missing: vec![20],
                    extra: vec![2],
                    not_compared: vec![3],
                    ends_unknown: vec![0],
                    confidence: Some(9),
                };
                let mut album = album(vec![paper(name, full)]);
                album.coherence.odd = odd.map(|odd| (odd, vec![4])).to_vec();
                let too_large = Err(PaperError::TooLarge);
                album.papers.push(Checked {
                    path: PathBuf::from("b.log"),
                    is_of_files: false,
                    result: too_large,
                });
                let said = Texts::new(locale.tag).explain_album(&album).unwrap();
                let all = [&said.headline]
                    .into_iter()
                    .chain(&said.lines)
                    .chain(&said.notes);
                for text in all {
                    let is_name = text.starts_with("album-");
                    assert!(!is_name && !text.contains('{'), "{}: {text}", locale.tag);
                }
            }
        }
    }
}

#[test]
fn the_odd_tracks_are_named() {
    let mut album = album(vec![]);
    album.coherence.odd = vec![(Odd::LossyOrigin, vec![2])];
    let said = Texts::new("en-US").explain_album(&album).unwrap();
    assert_eq!(said.headline, "Not all alike");
    assert!(said.lines[0].contains("03.flac"), "{:?}", said.lines);
}

#[test]
fn a_match_of_one_track_is_not_that_of_the_album() {
    let one = Comparison {
        matched: vec![0],
        missing: (2..=12).collect(),
        extra: (1..12).collect(),
        ..result(RipVerdict::Matches)
    };
    let said = explain(vec![paper("a.log", one)]);
    assert_eq!(said.headline, "Matches in part");
    assert!(
        said.lines[0].contains("1 of its 12 tracks"),
        "{:?}",
        said.lines
    );
}

#[test]
fn what_was_not_checked_at_the_ends_is_said() {
    let matches = Comparison {
        matched: (0..12).collect(),
        ends_unknown: vec![0, 11],
        ..result(RipVerdict::Matches)
    };
    let said = explain(vec![paper("a.log", matches)]);
    assert!(
        said.lines[1].contains("01.flac, 12.flac"),
        "{:?}",
        said.lines
    );
}

#[test]
fn tracks_that_are_not_in_a_log_are_not_an_accusation() {
    let said = explain(vec![paper("a.log", result(RipVerdict::NotFound))]);
    assert_eq!(said.headline, "Nothing to compare");
    assert!(said.lines[0].contains("proves nothing"), "{:?}", said.lines);
}

#[test]
fn a_cut_at_the_end_is_worth_a_listen() {
    let mut album = album(vec![]);
    album.cut_at_end = vec![4];
    let said = Texts::new("en-US").explain_album(&album).unwrap();
    assert_eq!(said.headline, "Worth a listen");
    assert!(said.lines[0].contains("05.flac"), "{:?}", said.lines);
}
