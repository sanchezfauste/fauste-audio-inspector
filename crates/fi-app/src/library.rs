//! What the list was made of, to make it again the next time.

use std::collections::{BTreeSet, HashSet};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use crate::store;

/// Grows when the file changes its shape.
const VERSION: u32 = 1;

/// The version and the paths, which may not be text.
type Kept = (u32, Vec<OsString>, Vec<OsString>);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Library {
    /// The files and folders that were added, in order.
    pub added: Vec<PathBuf>,
    /// Files of those folders that were taken off, without links.
    pub removed: BTreeSet<PathBuf>,
}

impl Library {
    /// Empty if there is none that can be read.
    pub fn load(file: &Path) -> Self {
        let kept = store::read::<Kept>(file).filter(|(version, ..)| *version == VERSION);
        let (_, added, removed) = kept.unwrap_or_default();
        Self {
            added: added.into_iter().map(PathBuf::from).collect(),
            removed: removed.into_iter().map(PathBuf::from).collect(),
        }
    }

    /// An empty one leaves no file.
    pub fn save(&self, file: &Path) -> io::Result<()> {
        if self.added.is_empty() {
            return match std::fs::remove_file(file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        let paths = |paths: &mut dyn Iterator<Item = &PathBuf>| -> Vec<OsString> {
            paths.map(|path| path.clone().into_os_string()).collect()
        };
        let added = paths(&mut self.added.iter());
        let kept: Kept = (VERSION, added, paths(&mut self.removed.iter()));
        store::write(file, &kept)
    }

    /// Gives those that were not there.
    pub(crate) fn add(&mut self, paths: impl Iterator<Item = PathBuf>) -> Vec<PathBuf> {
        let mut known: HashSet<&Path> = self.added.iter().map(PathBuf::as_path).collect();
        let paths: Vec<PathBuf> = paths.collect();
        let new = paths.iter().filter(|path| known.insert(path.as_path()));
        let new: Vec<PathBuf> = new.cloned().collect();
        self.added.extend(new.iter().cloned());
        new
    }

    /// Forgets what was added, as if it never had been.
    pub(crate) fn forget(&mut self, paths: &HashSet<PathBuf>) {
        self.added.retain(|added| !paths.contains(added));
    }

    /// Takes a file off: `path` is how it was found, and `real` has no links.
    pub(crate) fn remove(&mut self, path: &Path, real: &Path) {
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
        self.added.retain(|added| *added != path);
        if self.added.iter().any(|added| path.starts_with(added)) {
            self.removed.insert(real.to_owned());
        }
    }
}
