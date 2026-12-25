//! Values in files of the application's own, which end in the MD5 of the
//! rest: what a power cut or another program left there is not taken for one.

use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use md5::{Digest, Md5};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// The ending of a file that is not finished.
pub const UNFINISHED: &str = "new";

/// Writes a new file that then takes the place of the old one. Several can be
/// written at once, also by other windows.
pub fn write<T: Serialize>(file: &Path, value: &T) -> io::Result<()> {
    let mut bytes = postcard::to_stdvec(value).map_err(io::Error::other)?;
    let digest = Md5::digest(&bytes);
    bytes.extend_from_slice(&digest);
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    replace(file, &bytes)
}

/// The same for the bytes of any file, in a folder that is there. If the old
/// one is a link, what it leads to stays as it is.
pub fn replace(file: &Path, bytes: &[u8]) -> io::Result<()> {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let new = file.with_extension(format!("{}-{count}.{UNFINISHED}", std::process::id()));
    let written = std::fs::File::create(&new)
        .and_then(|mut out| out.write_all(bytes))
        .and_then(|()| std::fs::rename(&new, file));
    if written.is_err() {
        // Half a file on a full disk helps nobody.
        let _ = std::fs::remove_file(&new);
    }
    written
}

/// `None` if there is no such value there, for whatever reason.
pub fn read<T: DeserializeOwned>(file: &Path) -> Option<T> {
    let bytes = std::fs::read(file).ok()?;
    let (value, digest) = bytes.split_last_chunk::<16>()?;
    if Md5::digest(value).as_slice() != digest {
        return None;
    }
    let (value, rest) = postcard::take_from_bytes(value).ok()?;
    rest.is_empty().then_some(value)
}
