use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use fi_app::session::{Session, TrackState};
use tempfile::{TempDir, tempdir};

use crate::support::{idle, light_wav, until, wav};

fn folder(files: usize, seconds: f32) -> (TempDir, PathBuf) {
    folder_of(files, wav(seconds))
}

fn light_folder(files: usize, seconds: f32) -> (TempDir, PathBuf) {
    folder_of(files, light_wav(seconds))
}

fn folder_of(files: usize, wav: Vec<u8>) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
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
    let (_dir, path) = light_folder(3, 20.0);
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
    let (_dir, path) = light_folder(3, 20.0);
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
    let (_dir, path) = light_folder(1, 5.0);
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

#[test]
fn a_cancelled_file_is_analysed_when_it_is_added_again() {
    let (_dir, path) = light_folder(6, 20.0);
    let mut session = Session::new(Some(1), || {}).unwrap();
    session.add(vec![path.clone()]);
    until(&mut session, |s| s.tracks().len() == 6);
    session.cancel();
    let ids: Vec<_> = session.tracks().iter().map(|track| track.id).collect();
    session.add(vec![path]);
    // The old jobs end meanwhile, and must not count as the new ones.
    until(&mut session, |s| !s.progress().listing && idle(s));
    let now: Vec<_> = session.tracks().iter().map(|track| track.id).collect();
    assert_eq!(now, ids);
    for track in session.tracks() {
        assert!(matches!(track.state, TrackState::Done(_)), "{track:?}");
    }
}

#[test]
fn a_file_that_can_be_opened_now_is_analysed_when_it_is_added_again() {
    let (_dir, path) = folder(1, 0.5);
    let file = path.join("1.wav");
    let good = std::fs::read(&file).unwrap();
    std::fs::write(&file, "nothing").unwrap();
    let mut session = session();
    session.add(vec![file.clone()]);
    until(&mut session, |s| s.tracks().len() == 1 && idle(s));
    assert!(matches!(
        session.tracks()[0].state,
        TrackState::NotOpened(_)
    ));
    std::fs::write(&file, good).unwrap();
    session.add(vec![file]);
    until(&mut session, idle);
    assert!(matches!(session.tracks()[0].state, TrackState::Done(_)));
    assert_eq!(session.tracks().len(), 1);
}

fn has_album(session: &Session, folder: &Path) -> bool {
    session.album(folder).is_some()
}

#[test]
fn an_album_is_looked_at_when_all_its_tracks_are_done() {
    let (_dir, path) = folder(2, 0.1);
    std::fs::write(
        path.join("a.md5"),
        "00112233445566778899aabbccddeeff *1.wav\n",
    )
    .unwrap();
    let mut session = session();
    session.add(vec![path.clone()]);
    until(&mut session, |s| has_album(s, &path));
    let album = session.album(&path).unwrap();
    assert_eq!((album.tracks.len(), album.papers.len()), (2, 1));
    // Without one of its tracks it is not the album any more.
    let id = session.tracks()[0].id;
    session.remove(id);
    assert!(!has_album(&session, &path));
    // Added again, it is.
    session.add(vec![path.clone()]);
    until(&mut session, |s| has_album(s, &path));
    session.clear();
    assert!(!has_album(&session, &path));
}

#[test]
fn part_of_a_folder_is_no_album() {
    let (_dir, path) = folder(2, 0.1);
    let mut session = session();
    session.add(vec![path.join("1.wav")]);
    until(&mut session, |s| s.tracks().len() == 1 && idle(s));
    std::thread::sleep(Duration::from_millis(100));
    session.update();
    assert!(!has_album(&session, &path));
}

fn album_names(session: &Session, folder: &Path) -> Vec<String> {
    let tracks = &session.album(folder).unwrap().tracks;
    let name =
        |t: &fi_album::AlbumTrack| t.path.file_name().unwrap().to_string_lossy().into_owned();
    tracks.iter().map(name).collect()
}

#[test]
fn an_album_is_in_its_order_whatever_the_list_is_in() {
    let (_dir, path) = folder(3, 0.1);
    let mut session = session();
    session.add(vec![path.join("3.wav")]);
    until(&mut session, |s| s.tracks().len() == 1);
    session.add(vec![path.clone()]);
    until(&mut session, |s| has_album(s, &path));
    assert_eq!(names(&session)[0], "3.wav");
    assert_eq!(album_names(&session, &path), ["1.wav", "2.wav", "3.wav"]);
}

#[test]
fn a_folder_is_looked_at_again_after_a_removal() {
    let (_dir, path) = folder(2, 0.1);
    let mut session = session();
    session.add(vec![path.clone()]);
    until(&mut session, |s| has_album(s, &path));
    std::fs::remove_file(path.join("1.wav")).unwrap();
    session.remove(session.tracks()[0].id);
    until(&mut session, |s| has_album(s, &path));
    assert_eq!(album_names(&session, &path), ["2.wav"]);
}

#[cfg(unix)]
#[test]
fn a_track_added_again_through_a_link_renews_its_own_album() {
    let (dir, path) = folder(2, 0.1);
    let bad = path.join("2.wav");
    let good = std::fs::read(&bad).unwrap();
    std::fs::write(&bad, "nothing").unwrap();
    let link = dir.path().parent().unwrap().join(format!(
        "{}-link",
        dir.path().file_name().unwrap().to_string_lossy()
    ));
    std::os::unix::fs::symlink(&path, &link).unwrap();
    let mut session = session();
    session.add(vec![path.clone()]);
    until(&mut session, |s| has_album(s, &path));
    std::fs::write(&bad, good).unwrap();
    session.add(vec![link.join("2.wav")]);
    let is_whole = |s: &Session| {
        let album = s.album(&path);
        album.is_some_and(|album| album.tracks.iter().all(|t| t.report.is_some()))
    };
    until(&mut session, is_whole);
    std::fs::remove_file(&link).unwrap();
}
