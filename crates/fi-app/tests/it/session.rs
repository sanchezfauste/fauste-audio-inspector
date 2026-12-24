use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use fi_app::session::{Session, TrackState};
use tempfile::{TempDir, tempdir};

use crate::support::{idle, until, wav};

fn folder(files: usize, seconds: f32) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let wav = wav(seconds);
    for n in 1..=files {
        std::fs::write(dir.path().join(format!("{n}.wav")), &wav).unwrap();
    }
    let path = dir.path().to_owned();
    (dir, path)
}

fn session() -> Session {
    Session::new(Some(2), || {}).unwrap()
}

fn names(session: &Session) -> Vec<String> {
    let name = |path: &Path| path.file_name().unwrap().to_string_lossy().into_owned();
    session.tracks().iter().map(|t| name(&t.path)).collect()
}

#[test]
fn results_arrive_without_waiting() {
    let (_dir, path) = folder(3, 20.0);
    let woken = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&woken);
    let mut session = Session::new(Some(2), move || {
        count.fetch_add(1, Ordering::Relaxed);
    })
    .unwrap();
    let start = Instant::now();
    session.add(vec![path]);
    session.update();
    assert!(start.elapsed() < Duration::from_millis(200));
    until(&mut session, |s| s.tracks().len() == 3 && idle(s));
    let done = |state: &TrackState| matches!(state, TrackState::Done(_));
    assert!(session.tracks().iter().all(|t| done(&t.state)));
    // The list, and each result.
    assert!(woken.load(Ordering::Relaxed) >= 4);
}

#[test]
fn tracks_keep_the_order_of_the_disk() {
    let (_dir, path) = folder(11, 0.1);
    let mut session = session();
    session.add(vec![path]);
    until(&mut session, |s| s.tracks().len() == 11 && idle(s));
    let expected: Vec<String> = (1..=11).map(|n| format!("{n}.wav")).collect();
    assert_eq!(names(&session), expected);
}

#[test]
fn the_same_folder_twice_adds_nothing() {
    let (_dir, path) = folder(2, 0.1);
    let mut session = session();
    session.add(vec![path.clone()]);
    session.add(vec![path.clone(), path.join("1.wav")]);
    until(&mut session, |s| s.tracks().len() >= 2 && idle(s));
    assert_eq!(names(&session), ["1.wav", "2.wav"]);
}

#[test]
fn a_removed_track_does_not_come_back_until_it_is_added() {
    let (_dir, path) = folder(3, 20.0);
    let mut session = session();
    session.add(vec![path.clone()]);
    until(&mut session, |s| s.tracks().len() == 3);
    let second = session.tracks()[1].id;
    session.remove(second);
    assert_eq!(names(&session), ["1.wav", "3.wav"]);
    until(&mut session, idle);
    assert_eq!(names(&session), ["1.wav", "3.wav"]);
    session.add(vec![path]);
    until(&mut session, |s| s.tracks().len() == 3 && idle(s));
}

#[test]
fn cancel_leaves_finished_results() {
    let (_dir, path) = folder(1, 0.1);
    let (_other, long) = folder(6, 120.0);
    let mut session = session();
    session.add(vec![path]);
    until(&mut session, |s| s.tracks().len() == 1 && idle(s));
    session.add(vec![long]);
    until(&mut session, |s| s.tracks().len() == 7);
    session.cancel();
    assert!(idle(&session));
    assert!(matches!(session.tracks()[0].state, TrackState::Done(_)));
    let last = &session.tracks()[6].state;
    assert!(matches!(last, TrackState::Cancelled));
}

#[test]
fn cancel_ends_a_listing_too() {
    let (_dir, path) = folder(3, 0.1);
    let mut session = session();
    session.add(vec![path.clone()]);
    session.cancel();
    assert!(idle(&session));
    std::thread::sleep(Duration::from_millis(300));
    session.update();
    assert!(session.tracks().is_empty());
    session.add(vec![path]);
    until(&mut session, |s| s.tracks().len() == 3 && idle(s));
}

#[test]
fn an_unreadable_path_is_a_row_with_its_reason() {
    let (_dir, path) = folder(1, 0.1);
    std::fs::write(path.join("2.flac"), "nothing").unwrap();
    let mut session = session();
    session.add(vec![path.clone(), path.join("gone.wav")]);
    until(&mut session, |s| s.tracks().len() == 3 && idle(s));
    let failed = |state: &TrackState| matches!(state, TrackState::NotOpened(_));
    let failures = session.tracks().iter().filter(|t| failed(&t.state));
    assert_eq!(failures.count(), 2);
}

#[test]
fn clear_empties_the_list_and_everything_can_be_added_again() {
    let (_dir, path) = folder(2, 0.1);
    let mut session = session();
    session.add(vec![path.clone()]);
    until(&mut session, |s| s.tracks().len() == 2 && idle(s));
    session.clear();
    assert!(session.tracks().is_empty());
    session.add(vec![path]);
    until(&mut session, |s| s.tracks().len() == 2 && idle(s));
}

#[test]
fn dropping_the_session_ends_its_jobs() {
    let (_dir, path) = folder(8, 120.0);
    let woken = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&woken);
    let mut session = Session::new(Some(1), move || {
        count.fetch_add(1, Ordering::Relaxed);
    })
    .unwrap();
    session.add(vec![path]);
    until(&mut session, |s| s.tracks().len() == 8);
    let start = Instant::now();
    drop(session);
    // The wake-up is held by the jobs: when it is gone, so are they.
    while Arc::strong_count(&woken) > 1 {
        assert!(start.elapsed() < Duration::from_secs(5), "still working");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn analysing_leaves_the_file_unchanged() {
    let (_dir, path) = folder(1, 5.0);
    let file = path.join("1.wav");
    let state = || {
        let meta = std::fs::metadata(&file).unwrap();
        (std::fs::read(&file).unwrap(), meta.modified().unwrap())
    };
    let before = state();
    let mut session = session();
    session.add(vec![path.clone()]);
    until(&mut session, |s| s.tracks().len() == 1 && idle(s));
    let done = fi_analysis::spectrogram(&file, None, &false.into());
    assert!(done.unwrap().is_some());
    assert_eq!(state(), before);
    assert_eq!(std::fs::read_dir(&path).unwrap().count(), 1);
}
