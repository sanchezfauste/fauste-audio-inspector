//! The results of the analysis, kept to not work them out again.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fi_analysis::{REPORT_VERSION, Report, THRESHOLDS_VERSION, analyze};
use fi_decode::OpenError;
use fi_model::Integrity;
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};

use crate::store;

const ENDING: &str = "report";

/// Some disks tell times apart by two seconds, so a file may change after it
/// was read and keep its time. One this recent is not kept.
const RECENT: Duration = Duration::from_secs(3);

/// A folder with one small file for each file of audio.
#[derive(Debug, Clone)]
pub struct Cache {
    folder: PathBuf,
}

/// What has to be the same for a result to count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    versions: (u32, u32),
    bytes: u64,
    /// Since 1970, or before it.
    changed: (bool, Duration),
}

impl Stamp {
    /// That of a file now. `None` if the system does not say.
    pub fn of(path: &Path) -> Option<Self> {
        Some(Self::with_time(path).ok()?.0)
    }

    fn with_time(path: &Path) -> io::Result<(Self, SystemTime)> {
        let file = std::fs::metadata(path)?;
        let time = file.modified()?;
        let changed = match time.duration_since(UNIX_EPOCH) {
            Ok(since) => (true, since),
            Err(before) => (false, before.duration()),
        };
        let stamp = Self {
            versions: (REPORT_VERSION, THRESHOLDS_VERSION),
            bytes: file.len(),
            changed,
        };
        Ok((stamp, time))
    }
}

impl Cache {
    /// The folder is made when there is something to keep.
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The result that is kept, or that of an analysis. `None` when `cancel`
    /// was set.
    pub fn analyze(&self, path: &Path, cancel: &AtomicBool) -> Result<Option<Report>, OpenError> {
        match self.kept(path) {
            Some(report) => Ok(Some(report)),
            None => self.analyze_again(path, cancel),
        }
    }

    /// The result that is kept of a file, if it has not changed since. A disk
    /// that fails can change it without a trace.
    pub fn kept(&self, path: &Path) -> Option<Report> {
        let stamp = Stamp::of(path)?;
        let (of, report) = store::read::<(Stamp, Report)>(&self.place(path))?;
        (of == stamp).then_some(report)
    }

    /// Analyses a file whatever is kept of it, and keeps the result.
    pub fn analyze_again(
        &self,
        path: &Path,
        cancel: &AtomicBool,
    ) -> Result<Option<Report>, OpenError> {
        let Ok((stamp, time)) = Stamp::with_time(path) else {
            return analyze(path, cancel);
        };
        let kept = self.place(path);
        let is_settled = time.elapsed().is_ok_and(|age| age > RECENT);
        let report = analyze(path, cancel)?;
        if let Some(report) = &report
            && is_settled
            // What could not be read may be the fault of the disk.
            && report.integrity != Integrity::Damaged
            && Stamp::of(path) == Some(stamp)
            && let Err(error) = store::write(&kept, &(stamp, report))
        {
            tracing::debug!(%error, "a result could not be kept");
        }
        Ok(report)
    }

    /// Where the result of a file goes. The name does not show its path.
    fn place(&self, path: &Path) -> PathBuf {
        let real = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        let digest = Md5::digest(real.as_os_str().as_encoded_bytes());
        let name: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        self.folder.join(name).with_extension(ENDING)
    }

    /// The files of the cache, and no others that may be there.
    fn files(&self) -> impl Iterator<Item = PathBuf> {
        let entries = std::fs::read_dir(&self.folder).into_iter().flatten();
        let files = entries.filter_map(|entry| Some(entry.ok()?.path()));
        files.filter(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let (start, rest) = name.split_once('.').unwrap_or_default();
            let ours = rest == ENDING || rest.ends_with(store::UNFINISHED);
            ours && start.len() == 32 && start.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    }

    /// How much they take, in bytes.
    pub fn size(&self) -> u64 {
        let sizes = self.files().filter_map(|path| path.metadata().ok());
        sizes.map(|file| file.len()).sum()
    }

    /// Deletes them.
    pub fn forget(&self) -> io::Result<()> {
        for path in self.files() {
            match std::fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }
}
