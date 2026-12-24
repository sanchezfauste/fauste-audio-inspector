//! Finding audio files.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

/// The files taken for audio inside a folder. The last ones are formats
/// that cannot be read yet, from `ape` on: they are found so that they can be named, not
/// skipped in silence.
pub const EXTENSIONS: &[&str] = &[
    "flac", "wav", "wave", "aif", "aiff", "aifc", "caf", "m4a", "m4b", "mp3", "aac", "ogg", "oga",
    "ape", "wv", "dsf", "dff", "opus", "tta", "tak", "wma", "mpc", "mp2", "mka", "w64", "rf64",
];

/// What was found under some paths.
#[derive(Debug, Default)]
pub struct Found {
    pub files: Vec<PathBuf>,
    /// Paths and folders that could not be read.
    pub unreadable: Vec<(PathBuf, io::Error)>,
}

/// The files named, and the audio files inside the folders named, in natural
/// order (2 before 10). No file is given twice, and links to folders are not
/// followed.
pub fn find_audio(paths: &[PathBuf]) -> Found {
    let mut found = Found::default();
    let mut seen = HashSet::new();
    for path in paths {
        match std::fs::metadata(path) {
            Ok(meta) if meta.is_dir() => folder(path, &mut found, &mut seen),
            Ok(_) => add(path, &mut found, &mut seen),
            Err(error) => found.unreadable.push((path.clone(), error)),
        }
    }
    found
}

fn folder(path: &Path, found: &mut Found, seen: &mut HashSet<PathBuf>) {
    let entries: io::Result<Vec<_>> = std::fs::read_dir(path).and_then(Iterator::collect);
    let mut entries = match entries {
        Ok(entries) => entries,
        Err(error) => {
            found.unreadable.push((path.to_owned(), error));
            return;
        }
    };
    entries.sort_by(|a, b| {
        let name = |e: &std::fs::DirEntry| e.file_name().to_string_lossy().into_owned();
        natural(&name(a), &name(b))
    });
    for entry in entries {
        let path = entry.path();
        // Does not follow links, so no folder leads back to itself.
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if is_folder {
            folder(&path, found, seen);
        } else if is_audio(&path) && path.is_file() {
            add(&path, found, seen);
        }
    }
}

fn add(path: &Path, found: &mut Found, seen: &mut HashSet<PathBuf>) {
    let real = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    if seen.insert(real) {
        found.files.push(path.to_owned());
    }
}

/// Whether a file is taken for audio, by its name. macOS leaves companions
/// named `._…` on other disks, which hold no audio.
pub fn is_audio(path: &Path) -> bool {
    let companion = path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with("._"));
    !companion
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| EXTENSIONS.iter().any(|known| e.eq_ignore_ascii_case(known)))
}

/// The order of an album: by name, with the numbers taken as numbers.
pub fn by_name(a: &Path, b: &Path) -> Ordering {
    let name = |path: &Path| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    natural(&name(a), &name(b))
}

/// Compares names with their numbers taken as numbers, ignoring case.
fn natural(a: &str, b: &str) -> Ordering {
    let key = |name: &str| {
        let mut key: Vec<(String, usize, String)> = Vec::new();
        let mut digits = false;
        for c in name.to_lowercase().chars() {
            if key.is_empty() || c.is_ascii_digit() != digits {
                key.push((String::new(), 0, String::new()));
            }
            digits = c.is_ascii_digit();
            if let Some((text, length, number)) = key.last_mut() {
                if !digits {
                    text.push(c);
                } else if c != '0' || !number.is_empty() {
                    // Without leading zeros, a longer number is larger.
                    number.push(c);
                    *length += 1;
                }
            }
        }
        key
    };
    key(a).cmp(&key(b)).then_with(|| a.cmp(b))
}
