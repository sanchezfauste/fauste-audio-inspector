use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use fi_analysis::{Report, analyze};
use fi_app::filter::{Filter, InAlbum, Show};
use fi_app::session::{Session, TrackState};
use fi_model::{Damage, FrameRange, Headline, Marks};
use tempfile::tempdir;

use crate::support::{idle, until, wav};

fn report(headline: Headline) -> Report {
    let dir = tempdir().unwrap();
    let file = dir.path().join("a.wav");
    std::fs::write(&file, wav(0.1)).unwrap();
    let report = analyze(&file, &AtomicBool::new(false)).unwrap().unwrap();
    Report {
        headline,
        damage: Some(Damage::default()),
        ..report
    }
}

/// The choices that a track is in, besides everything.
fn choices(state: &TrackState, album: InAlbum) -> Vec<Show> {
    assert!(Show::All.includes(state, album));
    let mut shows = Show::EVERY.to_vec();
    shows.retain(|show| *show != Show::All && show.includes(state, album));
    shows
}

fn done(report: Report) -> TrackState {
    TrackState::Done(Arc::new(report))
}

#[test]
fn each_result_is_in_its_choice() {
    for (headline, expected) in [
        (Headline::NoIndications, vec![]),
        (Headline::NotAssessed, vec![Show::NotAssessed]),
        (Headline::Suspicious, vec![Show::Attention]),
        (Headline::AlmostCertain, vec![Show::Attention]),
        (Headline::Damaged, vec![Show::Attention]),
    ] {
        let state = done(report(headline));
        assert_eq!(
            choices(&state, InAlbum::default()),
            expected,
            "{headline:?}"
        );
    }
    for state in [TrackState::Crashed, TrackState::Cancelled] {
        assert_eq!(choices(&state, InAlbum::default()), [Show::NotAssessed]);
    }
    assert!(choices(&TrackState::Waiting, InAlbum::default()).is_empty());
}

#[test]
fn an_album_can_put_a_track_in_a_choice() {
    let state = done(report(Headline::NoIndications));
    let differs = InAlbum {
        differs: true,
        ..InAlbum::default()
    };
    assert_eq!(choices(&state, differs), [Show::Attention]);
    let is_cut = InAlbum {
        is_cut: true,
        ..InAlbum::default()
    };
    assert_eq!(choices(&state, is_cut), [Show::Listen]);
}

#[test]
fn places_are_worth_a_listen_and_habits_are_not() {
    let clicks = |total| Marks {
        ranges: vec![FrameRange { start: 10, end: 11 }],
        total,
    };
    for (total, expected) in [(1, vec![Show::Listen]), (4000, vec![])] {
        let mut report = report(Headline::NoIndications);
        report.damage = Some(Damage {
            clicks: clicks(total),
            ..Damage::default()
        });
        assert_eq!(choices(&done(report), InAlbum::default()), expected);
    }
}

fn names(session: &Session, filter: &Filter) -> Vec<String> {
    let picked = filter.pick(session);
    let name = |id| {
        let path: PathBuf = session.track(id).unwrap().path.clone();
        path.file_name().unwrap().to_string_lossy().into_owned()
    };
    picked.tracks.into_iter().map(name).collect()
}

fn named(name: &str) -> Filter {
    Filter {
        name: name.to_owned(),
        ..Filter::default()
    }
}

#[test]
fn every_word_must_be_there_in_any_order() {
    let dir = tempdir().unwrap();
    let mut session = Session::new(Some(2), || {}).unwrap();
    for (album, names) in [
        ("Night Études", ["1 Rain.wav", "2 River.wav"]),
        ("Day", ["1 Rain.wav", "2 Sun.flac"]),
    ] {
        let folder = dir.path().join(album);
        std::fs::create_dir(&folder).unwrap();
        for name in names {
            std::fs::write(folder.join(name), wav(0.1)).unwrap();
        }
        session.add(vec![folder]);
        until(&mut session, idle);
    }
    assert_eq!(names(&session, &named("")).len(), 4);
    assert_eq!(names(&session, &named("  ")).len(), 4);
    assert_eq!(
        names(&session, &named("RAIN")),
        ["1 Rain.wav", "1 Rain.wav"]
    );
    assert_eq!(names(&session, &named("rain étu")), ["1 Rain.wav"]);
    assert_eq!(names(&session, &named("day")), ["1 Rain.wav", "2 Sun.flac"]);
    assert!(names(&session, &named("rain sun")).is_empty());
    // The numbers are of what the name lets through.
    let picked = named("day").pick(&session);
    assert_eq!(picked.counts, [2, 0, 0, 2]);
}

#[test]
fn an_album_is_in_one_place() {
    let dir = tempdir().unwrap();
    let mut session = Session::new(Some(2), || {}).unwrap();
    for (folder, name) in [("a", "1.wav"), ("b", "1.wav"), ("a", "2.wav")] {
        let folder = dir.path().join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(name), wav(0.1)).unwrap();
        session.add(vec![folder.join(name)]);
        until(&mut session, idle);
    }
    let picked = Filter::default().pick(&session);
    let folder = |id| session.track(id).unwrap().path.parent().unwrap().to_owned();
    let folders: Vec<_> = picked.tracks.into_iter().map(folder).collect();
    assert_eq!(folders[0], folders[1]);
    assert_ne!(folders[1], folders[2]);
}
