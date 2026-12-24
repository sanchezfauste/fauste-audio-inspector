use std::fs::{create_dir, write};
use std::path::{Path, PathBuf};

use fi_decode::find_audio;
use tempfile::tempdir;

fn names(root: &Path, files: &[PathBuf]) -> Vec<String> {
    let name = |f: &PathBuf| {
        f.strip_prefix(root)
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/")
    };
    files.iter().map(name).collect()
}

#[test]
fn audio_is_found_in_natural_order() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    create_dir(root.join("CD 10")).unwrap();
    create_dir(root.join("CD 2")).unwrap();
    for name in [
        "CD 10/1.flac",
        "CD 2/10 b.FLAC",
        "CD 2/9 a.flac",
        "CD 2/cover.jpg",
        "CD 2/album.cue",
        "track.dsf",
    ] {
        write(root.join(name), "").unwrap();
    }
    let found = find_audio(&[root.to_owned()]);
    assert_eq!(
        names(root, &found.files),
        [
            "CD 2/9 a.flac",
            "CD 2/10 b.FLAC",
            "CD 10/1.flac",
            "track.dsf"
        ]
    );
    assert!(found.unreadable.is_empty());
}

#[test]
fn a_named_file_is_always_tried_and_never_twice() {
    let dir = tempdir().unwrap();
    let odd = dir.path().join("sound.bin");
    let song = dir.path().join("song.flac");
    write(&odd, "").unwrap();
    write(&song, "").unwrap();
    let found = find_audio(&[
        odd.clone(),
        dir.path().to_owned(),
        song.clone(),
        odd.clone(),
    ]);
    assert_eq!(found.files, [odd, song]);
}

#[test]
fn a_path_that_does_not_exist_is_reported() {
    let found = find_audio(&[PathBuf::from("/nowhere/at/all")]);
    assert!(found.files.is_empty());
    assert_eq!(found.unreadable.len(), 1);
}

#[cfg(unix)]
#[test]
fn a_link_to_the_parent_folder_ends() {
    let dir = tempdir().unwrap();
    write(dir.path().join("a.flac"), "").unwrap();
    std::os::unix::fs::symlink(dir.path(), dir.path().join("again")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("a.flac"), dir.path().join("b.flac")).unwrap();
    let found = find_audio(&[dir.path().to_owned()]);
    assert_eq!(names(dir.path(), &found.files), ["a.flac"], "the same file");
}

#[test]
fn companion_files_of_macos_are_not_audio() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["01.flac", "._01.flac"] {
        std::fs::write(dir.path().join(name), "x").unwrap();
    }
    let found = fi_decode::find_audio(&[dir.path().to_owned()]);
    assert_eq!(found.files, [dir.path().join("01.flac")]);
}

#[cfg(unix)]
#[test]
fn a_named_pipe_is_not_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let pipe = dir.path().join("a.flac");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    let (sender, opened) = std::sync::mpsc::channel();
    std::thread::spawn(move || sender.send(fi_decode::Decoder::open(&pipe).is_err()));
    let wait = std::time::Duration::from_secs(20);
    assert_eq!(opened.recv_timeout(wait), Ok(true));
}
