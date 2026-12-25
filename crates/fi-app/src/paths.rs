//! Where the application keeps its own files.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Moves all of them to one folder.
pub const HOME_VARIABLE: &str = "FAUSTE_INSPECTOR_HOME";

/// The folder of settings and logs, whether it exists or not.
pub fn data_dir() -> Option<PathBuf> {
    data_dir_from(std::env::var_os(HOME_VARIABLE))
}

/// The same, for a value of [`HOME_VARIABLE`].
pub fn data_dir_from(home: Option<OsString>) -> Option<PathBuf> {
    if let Some(home) = home.filter(|home| !home.is_empty()) {
        return Some(home.into());
    }
    let dirs = directories::ProjectDirs::from("com", "sanchezfauste", "Fauste Audio Inspector")?;
    Some(dirs.data_local_dir().to_owned())
}

/// The folder of the results that are kept, whether it exists or not. The
/// system may empty it.
pub fn cache_dir() -> Option<PathBuf> {
    cache_dir_from(std::env::var_os(HOME_VARIABLE))
}

/// The same, for a value of [`HOME_VARIABLE`].
pub fn cache_dir_from(home: Option<OsString>) -> Option<PathBuf> {
    if let Some(home) = home.filter(|home| !home.is_empty()) {
        return Some(PathBuf::from(home).join("cache"));
    }
    let dirs = directories::ProjectDirs::from("com", "sanchezfauste", "Fauste Audio Inspector")?;
    Some(dirs.cache_dir().join("results"))
}

/// The notices of the libraries, where the packages put them.
pub fn notices() -> Option<PathBuf> {
    notices_of(&std::env::current_exe().ok()?)
}

/// The same, for a program that is there.
pub fn notices_of(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    // Beside it in the archives and on Windows; then Linux, and macOS.
    let places = [
        "licenses",
        "../share/doc/fauste-audio-inspector",
        "../Resources/licenses",
    ];
    let mut files = places.iter().map(|place| {
        let folder = folder.join(place);
        folder.join("THIRD-PARTY.html")
    });
    files.find(|file| file.is_file())
}
