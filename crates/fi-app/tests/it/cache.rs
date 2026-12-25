use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use fi_analysis::Report;
use fi_app::cache::Cache;
use fi_model::Integrity;
use tempfile::{TempDir, tempdir};

use crate::support::wav;

struct Place {
    dir: TempDir,
    cache: Cache,
}

fn place() -> Place {
    let dir = tempdir().unwrap();
    let cache = Cache::new(dir.path().join("cache"));
    Place { dir, cache }
}

fn long_ago() -> SystemTime {
    SystemTime::now() - Duration::from_secs(3600)
}

/// Writes a file as if it had been there for a while.
fn write(path: &Path, bytes: &[u8], at: SystemTime) {
    std::fs::write(path, bytes).unwrap();
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(at).unwrap();
}

impl Place {
    fn file(&self) -> PathBuf {
        self.dir.path().join("a song.wav")
    }

    fn analyze(&self) -> Report {
        let cancel = AtomicBool::new(false);
        self.cache.analyze(&self.file(), &cancel).unwrap().unwrap()
    }

    fn kept(&self) -> Vec<PathBuf> {
        let files = std::fs::read_dir(self.dir.path().join("cache"));
        let files = files.into_iter().flatten();
        files.map(|entry| entry.unwrap().path()).collect()
    }
}

/// The same size, and silence.
fn silence(like: &[u8]) -> Vec<u8> {
    let mut bytes = like.to_vec();
    bytes[44..].fill(0);
    bytes
}

fn is_silence(report: &Report) -> bool {
    report.mastering.silent.iter().all(|silent| *silent)
}

#[test]
fn a_result_is_read_and_not_worked_out_again() {
    let place = place();
    let (bytes, at) = (wav(0.5), long_ago());
    write(&place.file(), &bytes, at);
    let first = place.analyze();
    // Nobody can tell this file from the other without reading it.
    write(&place.file(), &silence(&bytes), at);
    assert_eq!(place.analyze(), first);
    assert!(!is_silence(&first));
}

#[test]
fn a_file_that_changed_is_analysed_again() {
    let place = place();
    let (bytes, at) = (wav(0.5), long_ago());
    write(&place.file(), &bytes, at);
    place.analyze();
    write(&place.file(), &silence(&bytes), at + Duration::from_secs(1));
    assert!(is_silence(&place.analyze()));
    write(&place.file(), &wav(0.6), at + Duration::from_secs(1));
    assert!(!is_silence(&place.analyze()));
    assert_eq!(place.kept().len(), 1, "one result for each file");
}

#[test]
fn a_file_written_just_now_is_not_kept() {
    let place = place();
    // It may change again within what the clock of the disk can tell.
    std::fs::write(place.file(), wav(0.5)).unwrap();
    place.analyze();
    assert!(place.kept().is_empty());
}

#[test]
fn a_broken_result_is_as_if_it_were_not_there() {
    let place = place();
    let (bytes, at) = (wav(0.5), long_ago());
    write(&place.file(), &bytes, at);
    place.analyze();
    write(&place.file(), &silence(&bytes), at);
    let kept = place.kept().remove(0);
    let whole = std::fs::read(&kept).unwrap();
    let mut changed = whole.clone();
    changed[whole.len() / 2] ^= 1;
    for broken in [&whole[..whole.len() / 2], &changed, &[], &[0; 40]] {
        std::fs::write(&kept, broken).unwrap();
        assert!(is_silence(&place.analyze()));
    }
}

#[test]
fn the_names_do_not_show_the_paths() {
    let place = place();
    write(&place.file(), &wav(0.5), long_ago());
    place.analyze();
    let kept = place.kept().remove(0);
    let name = kept.file_name().unwrap().to_str().unwrap();
    assert!(!name.contains("song"), "{name}");
    let bytes = std::fs::read(&kept).unwrap();
    assert!(!bytes.windows(4).any(|part| part == b"song"));
}

#[test]
fn a_damaged_file_is_not_kept() {
    let place = place();
    let bytes = wav(0.5);
    // What could not be read may be the fault of the disk.
    write(&place.file(), &bytes[..bytes.len() / 2], long_ago());
    assert_eq!(place.analyze().integrity, Integrity::Damaged);
    assert!(place.kept().is_empty());
}

#[test]
fn a_folder_that_cannot_be_written_stops_nothing() {
    let place = place();
    write(&place.file(), &wav(0.5), long_ago());
    std::fs::write(place.dir.path().join("cache"), "a file").unwrap();
    assert!(!is_silence(&place.analyze()));
}

#[test]
fn forgetting_leaves_nothing_and_says_how_much_there_was() {
    let place = place();
    assert_eq!(place.cache.size(), 0);
    place.cache.forget().unwrap();
    write(&place.file(), &wav(0.5), long_ago());
    place.analyze();
    let kept = place.kept().remove(0);
    assert_eq!(place.cache.size(), kept.metadata().unwrap().len());
    let other = place.dir.path().join("cache").join("notes.txt");
    std::fs::write(&other, "not ours").unwrap();
    place.cache.forget().unwrap();
    assert_eq!(place.cache.size(), 0);
    assert_eq!(place.kept(), [other]);
}
