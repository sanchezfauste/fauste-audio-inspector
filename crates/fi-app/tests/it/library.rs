use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use fi_app::cache::Cache;
use fi_app::library::Library;
use fi_app::session::{Session, TrackState};
use tempfile::tempdir;

use crate::support::{idle, light_wav, until, wav};

fn session() -> Session {
    Session::new(Some(2), || {}).unwrap()
}

/// Waits until all is read and analysed.
fn settle(session: &mut Session) {
    until(session, idle);
}

/// A session with what another one left, as after closing the window.
fn next(before: &Session, file: &Path) -> Session {
    before.library().save(file).unwrap();
    let mut session = session();
    session.restore(Library::load(file));
    settle(&mut session);
    session
}

fn names(session: &Session) -> Vec<String> {
    let name = |path: &Path| path.file_name().unwrap().to_string_lossy().into_owned();
    session.tracks().iter().map(|t| name(&t.path)).collect()
}

fn write(folder: &Path, names: &[&str]) {
    std::fs::create_dir_all(folder).unwrap();
    for name in names {
        std::fs::write(folder.join(name), wav(0.1)).unwrap();
    }
}

fn remove(session: &mut Session, name: &str) {
    let named = |path: &Path| path.file_name().unwrap() == name;
    let track = session.tracks().iter().find(|t| named(&t.path)).unwrap().id;
    session.remove(track);
}

#[test]
fn the_list_comes_back_with_new_files_and_without_those_gone() {
    let dir = tempdir().unwrap();
    let (album, file) = (dir.path().join("album"), dir.path().join("list"));
    write(&album, &["1.wav", "2.wav"]);
    write(dir.path(), &["alone.wav"]);
    let mut first = session();
    first.add(vec![album.clone(), dir.path().join("alone.wav")]);
    settle(&mut first);
    write(&album, &["3.wav"]);
    std::fs::remove_file(album.join("1.wav")).unwrap();
    assert_eq!(names(&next(&first, &file)), ["2.wav", "3.wav", "alone.wav"]);
}

#[test]
fn a_track_taken_off_does_not_come_back_until_it_is_added() {
    let dir = tempdir().unwrap();
    let (album, file) = (dir.path().join("album"), dir.path().join("list"));
    write(&album, &["1.wav", "2.wav"]);
    write(dir.path(), &["alone.wav"]);
    let mut first = session();
    first.add(vec![album.clone(), dir.path().join("alone.wav")]);
    settle(&mut first);
    remove(&mut first, "1.wav");
    remove(&mut first, "alone.wav");
    let mut second = next(&first, &file);
    assert_eq!(names(&second), ["2.wav"]);
    second.add(vec![album]);
    settle(&mut second);
    assert_eq!(names(&next(&second, &file)), ["1.wav", "2.wav"]);
}

#[test]
fn an_emptied_list_stays_empty() {
    let dir = tempdir().unwrap();
    let (album, file) = (dir.path().join("album"), dir.path().join("list"));
    write(&album, &["1.wav"]);
    let mut first = session();
    first.add(vec![album]);
    settle(&mut first);
    first.library().save(&file).unwrap();
    first.clear();
    assert!(names(&next(&first, &file)).is_empty());
    assert!(!file.exists(), "an empty list leaves no file");
}

#[test]
fn a_disk_that_is_not_there_does_not_lose_the_list() {
    let dir = tempdir().unwrap();
    let (album, file) = (dir.path().join("album"), dir.path().join("list"));
    write(&album, &["1.wav"]);
    let mut first = session();
    first.add(vec![album.clone()]);
    settle(&mut first);
    let away = dir.path().join("away");
    std::fs::rename(&album, &away).unwrap();
    let second = next(&first, &file);
    // It is said, not skipped.
    let state = &second.tracks()[0].state;
    assert!(matches!(state, TrackState::NotOpened(_)), "{state:?}");
    std::fs::rename(&away, &album).unwrap();
    assert_eq!(names(&next(&second, &file)), ["1.wav"]);
}

#[test]
fn a_list_that_cannot_be_read_is_empty() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("list");
    assert_eq!(Library::load(&file), Library::default());
    std::fs::write(&file, "something else that is long enough").unwrap();
    assert_eq!(Library::load(&file), Library::default());
}

#[cfg(target_os = "linux")]
#[test]
fn names_that_are_not_text_are_kept() {
    use std::os::unix::ffi::OsStringExt;
    let dir = tempdir().unwrap();
    let name = std::ffi::OsString::from_vec(b"caf\xe9.wav".to_vec());
    let song = dir.path().join(name);
    std::fs::write(&song, wav(0.1)).unwrap();
    let mut first = session();
    first.add(vec![song.clone()]);
    settle(&mut first);
    let second = next(&first, &dir.path().join("list"));
    assert_eq!(second.tracks()[0].path, song);
}

#[test]
fn results_are_there_the_next_time() {
    let dir = tempdir().unwrap();
    let song = dir.path().join("1.wav");
    std::fs::write(&song, light_wav(1.0)).unwrap();
    let at = SystemTime::now() - Duration::from_secs(60);
    let settled = |path: &PathBuf| {
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(at).unwrap();
    };
    settled(&song);
    let analysed = || {
        let cache = Cache::new(dir.path().join("cache"));
        let mut session = session().with_cache(Some(cache));
        session.add(vec![song.clone()]);
        settle(&mut session);
        match &session.tracks()[0].state {
            TrackState::Done(report) => report.clone(),
            other => panic!("{other:?}"),
        }
    };
    let first = analysed();
    let mut silence = std::fs::read(&song).unwrap();
    silence[44..].fill(0);
    std::fs::write(&song, silence).unwrap();
    settled(&song);
    assert_eq!(analysed(), first);
}

#[test]
fn the_first_track_added_is_told_once() {
    let dir = tempdir().unwrap();
    write(dir.path(), &["1.wav", "2.wav"]);
    let mut session = session();
    session.restore(Library::default());
    session.add(vec![dir.path().to_owned()]);
    settle(&mut session);
    let first = session.tracks()[0].id;
    assert_eq!(session.arrived(), Some(first));
    assert_eq!(session.arrived(), None);
    // Also one that was there already.
    session.add(vec![dir.path().join("2.wav")]);
    settle(&mut session);
    assert_eq!(session.arrived(), Some(session.tracks()[1].id));
}

#[test]
fn each_change_grows_the_revision() {
    let dir = tempdir().unwrap();
    write(dir.path(), &["1.wav", "2.wav"]);
    let mut session = session();
    let mut last = session.revision();
    let mut grows = |session: &Session| {
        let now = session.revision();
        assert!(now > last);
        last = now;
    };
    session.add(vec![dir.path().to_owned()]);
    settle(&mut session);
    grows(&session);
    remove(&mut session, "1.wav");
    grows(&session);
    session.clear();
    grows(&session);
}

/// The file changed without a trace, as a failing disk does: what is kept is
/// from another day, and is said to be.
#[test]
fn a_file_can_be_checked_again() {
    let dir = tempdir().unwrap();
    let song = dir.path().join("1.wav");
    std::fs::write(&song, light_wav(0.5)).unwrap();
    let at = SystemTime::now() - Duration::from_secs(60);
    let settled = |path: &Path| {
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(at).unwrap();
    };
    settled(&song);
    let open = || {
        let cache = Cache::new(dir.path().join("cache"));
        let mut session = session().with_cache(Some(cache));
        session.add(vec![song.clone()]);
        settle(&mut session);
        session
    };
    assert!(!open().tracks()[0].is_kept);
    let mut silence = std::fs::read(&song).unwrap();
    silence[44..].fill(0);
    std::fs::write(&song, silence).unwrap();
    settled(&song);
    let is_silent = |session: &Session| match &session.tracks()[0].state {
        TrackState::Done(report) => report.mastering.silent.iter().all(|silent| *silent),
        other => panic!("{other:?}"),
    };
    let mut second = open();
    assert!(second.tracks()[0].is_kept && !is_silent(&second));
    let id = second.tracks()[0].id;
    second.analyze_again(id);
    settle(&mut second);
    assert!(is_silent(&second), "it was not read again");
    assert!(!second.tracks()[0].is_kept);
    assert_eq!(second.tracks()[0].id, id);
    // The new result is the one kept.
    assert!(is_silent(&open()));
}

#[test]
fn a_folder_cancelled_while_it_is_read_is_forgotten() {
    let dir = tempdir().unwrap();
    let (known, wrong) = (dir.path().join("known"), dir.path().join("wrong"));
    write(&known, &["1.wav"]);
    write(&wrong, &["2.wav"]);
    let mut session = session();
    session.add(vec![known.clone()]);
    settle(&mut session);
    // Its list is not taken in before it is cancelled.
    session.add(vec![wrong, known.clone()]);
    session.cancel();
    assert_eq!(session.library().added, [known]);
}

#[test]
fn many_files_are_added_at_once() {
    let paths: Vec<PathBuf> = (0..20_000)
        .map(|n| PathBuf::from(format!("/nowhere/{n}.wav")))
        .collect();
    let mut session = session();
    let start = std::time::Instant::now();
    session.add(paths.clone());
    session.add(paths);
    let took = start.elapsed();
    assert_eq!(session.library().added.len(), 20_000);
    assert!(took < Duration::from_secs(2), "{took:?}");
}
