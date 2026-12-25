//! What a person can change, kept in one file.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use fi_analysis::Spectrogram;

use crate::library::Library;

/// The least room between the ends of the range, in dB.
pub const LEAST_RANGE: f32 = 20.0;
const MOST_THREADS: i64 = 256;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// A BCP-47 tag; without it, that of the system.
    pub language: Option<String>,
    /// Files analysed at the same time; without it, by the processor.
    pub threads: Option<usize>,
    /// The levels that the colours of the spectrogram go over, in dBFS.
    pub range_db: (f32, f32),
    /// The list is there again the next time.
    pub keep_list: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            threads: None,
            range_db: (-120.0, 0.0),
            keep_list: true,
        }
    }
}

/// Why the settings are not those that were saved.
#[derive(Debug)]
pub struct Problem(pub String);

impl Settings {
    /// Reads the settings. Whatever is wrong is its default, because no file
    /// may keep the application from opening.
    pub fn load(file: &Path) -> (Self, Option<Problem>) {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            Err(error) => return (Self::default(), Some(Problem(error.to_string()))),
        };
        let table: toml::Table = match text.parse() {
            Ok(table) => table,
            Err(error) => {
                let problem = Problem(error.to_string());
                return (Self::default(), Some(problem));
            }
        };
        let default = Self::default();
        let settings = Self {
            language: table
                .get("language")
                .and_then(toml::Value::as_str)
                .map(str::to_owned),
            threads: table
                .get("threads")
                .and_then(toml::Value::as_integer)
                .filter(|threads| (1..=MOST_THREADS).contains(threads))
                .map(|threads| threads as usize),
            range_db: table
                .get("range_db")
                .and_then(range)
                .unwrap_or(default.range_db),
            keep_list: table
                .get("keep_list")
                .and_then(toml::Value::as_bool)
                .unwrap_or(default.keep_list),
        };
        (settings, None)
    }

    /// Writes the settings to a new file that then takes the place of the old
    /// one, so that a power cut leaves one or the other.
    pub fn save(&self, file: &Path) -> io::Result<()> {
        let mut table = toml::Table::new();
        if let Some(language) = &self.language {
            table.insert("language".to_owned(), language.clone().into());
        }
        if let Some(threads) = self.threads {
            table.insert("threads".to_owned(), (threads as i64).into());
        }
        let (low, high) = self.range_db;
        let range = vec![f64::from(low), f64::from(high)];
        table.insert("range_db".to_owned(), range.into());
        table.insert("keep_list".to_owned(), self.keep_list.into());
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let new = file.with_extension("new");
        let mut out = std::fs::File::create(&new)?;
        out.write_all(table.to_string().as_bytes())?;
        out.sync_all()?;
        drop(out);
        std::fs::rename(&new, file)
    }
}

/// Makes a file next to the settings, and takes it away.
fn try_folder(file: &Path) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let new = file.with_extension("new");
    std::fs::File::create(&new)?;
    std::fs::remove_file(new)
}

fn range(value: &toml::Value) -> Option<(f32, f32)> {
    let number = |value: &toml::Value| {
        let whole = value.as_integer().map(|n| n as f32);
        whole.or_else(|| value.as_float().map(|n| n as f32))
    };
    let [low, high] = value.as_array()?.as_slice() else {
        return None;
    };
    let (low, high) = (number(low)?, number(high)?);
    let fits = low >= Spectrogram::LOWEST && high <= 0.0 && high - low >= LEAST_RANGE;
    fits.then_some((low, high))
}

/// Something with a file of its own.
pub trait Saved: Send + 'static {
    fn save_to(&self, file: &Path) -> io::Result<()>;
}

impl Saved for Settings {
    fn save_to(&self, file: &Path) -> io::Result<()> {
        self.save(file)
    }
}

impl Saved for Library {
    fn save_to(&self, file: &Path) -> io::Result<()> {
        self.save(file)
    }
}

/// Saves in a thread of its own, one at a time. Dropping it waits for the
/// last one, which is over at once.
pub struct Saver<T> {
    sender: Option<Sender<T>>,
    results: Receiver<io::Result<()>>,
    thread: Option<JoinHandle<()>>,
}

impl<T: Saved> Saver<T> {
    /// Its first result says whether the file can be written.
    pub fn new(file: PathBuf, wake: impl Fn() + Send + 'static) -> Self {
        let (sender, wanted) = channel::<T>();
        let (answers, results) = channel();
        let thread = std::thread::spawn(move || {
            let _ = answers.send(try_folder(&file));
            wake();
            for value in wanted {
                let _ = answers.send(value.save_to(&file));
                wake();
            }
        });
        Self {
            sender: Some(sender),
            results,
            thread: Some(thread),
        }
    }

    pub fn save(&self, value: T) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(value);
        }
    }

    /// How the last save ended, once. Never waits.
    pub fn result(&self) -> Option<io::Result<()>> {
        self.results.try_iter().last()
    }
}

impl<T> Drop for Saver<T> {
    fn drop(&mut self) {
        self.sender = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
