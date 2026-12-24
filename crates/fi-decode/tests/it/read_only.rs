use std::sync::atomic::AtomicBool;

use fi_decode::check_file;
use tempfile::tempdir;

use crate::support::fixture;

#[test]
fn checking_a_file_leaves_it_unchanged() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.flac");
    std::fs::copy(fixture("tone16.flac"), &path).unwrap();
    let writable = std::fs::metadata(&path).unwrap().permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    std::fs::set_permissions(&path, read_only).unwrap();
    let state = || {
        let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
        (std::fs::read(&path).unwrap(), modified)
    };
    let before = state();

    let check = check_file(&path, &AtomicBool::new(false)).unwrap();

    assert!(check.is_some());
    assert!(state() == before, "the file changed");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    // Windows does not delete read-only files with their folder.
    std::fs::set_permissions(&path, writable).unwrap();
}
