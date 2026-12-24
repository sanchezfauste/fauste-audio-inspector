//! What the window works on: the files added, and their results. It knows
//! nothing of how they are shown.

use std::collections::{HashMap, HashSet};
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use fi_album::{Album, AlbumTrack, album, is_whole};
use fi_analysis::{Job, JobResult, Pool, Report, analyze};
use fi_decode::{OpenError, find_audio};

use crate::cache::Cache;
use crate::library::Library;

/// A track of the list, for as long as the session lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrackId(u64);

#[derive(Debug)]
pub struct Track {
    pub id: TrackId,
    pub path: PathBuf,
    pub state: TrackState,
    /// The path without links, to know the file by.
    real: PathBuf,
    job: Option<Job>,
    /// The number of its analysis, to know a late result of an older one.
    analysis: u64,
}

#[derive(Debug, Clone)]
pub enum TrackState {
    Waiting,
    Done(Arc<Report>),
    NotOpened(Arc<OpenError>),
    /// An error of the application.
    Crashed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub all: usize,
    /// Whether folders are still being read, so that `all` can grow.
    pub listing: bool,
}

/// What other threads send.
enum News {
    /// The files found by one [`Session::add`], or by [`Session::restore`].
    Listed {
        round: u64,
        files: Vec<Listed>,
        is_restored: bool,
    },
    Result {
        id: TrackId,
        analysis: u64,
        result: JobResult,
    },
    Album {
        folder: PathBuf,
        looked: Arc<AtomicBool>,
        album: Option<Album>,
    },
}

/// A folder looked at as a whole.
struct Folder {
    /// Stops the look. Its address tells one look from another.
    cancel: Arc<AtomicBool>,
    album: Option<Arc<Album>>,
}

impl Drop for Folder {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// A folder to look at.
struct Look {
    folder: PathBuf,
    tracks: Vec<AlbumTrack>,
    cancel: Arc<AtomicBool>,
}

struct Listed {
    path: PathBuf,
    real: PathBuf,
    error: Option<io::Error>,
}

pub struct Session {
    pool: Pool,
    cache: Option<Cache>,
    library: Library,
    /// The first track of the last ones added.
    arrived: Option<TrackId>,
    /// Grows with each change of the tracks or of what is known of them.
    revision: u64,
    wake: Arc<dyn Fn() + Send + Sync>,
    sender: Sender<News>,
    news: Receiver<News>,
    /// In the order they were added, which is that of their numbers.
    tracks: Vec<Track>,
    known: HashMap<PathBuf, TrackId>,
    folders: HashMap<PathBuf, Folder>,
    /// To the thread that looks at folders, one after another: each can read
    /// whole files.
    looks: Sender<Look>,
    /// Folders whose tracks changed since they were looked at.
    changed: HashSet<PathBuf>,
    /// A track was removed, and no news will come of it.
    is_removed: bool,
    /// How many analyses were started.
    analyses: u64,
    next: u64,
    waiting: usize,
    /// How many folders are being read.
    listing: usize,
    /// Changes when everything is cancelled, so that older lists are ignored.
    round: u64,
}

impl Session {
    /// `wake` is called from other threads when [`Self::update`] has
    /// something to take in.
    pub fn new(
        threads: Option<usize>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let (sender, news) = channel();
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
        let (looks, asked) = channel();
        let (answers, awake) = (sender.clone(), Arc::clone(&wake));
        std::thread::Builder::new()
            .name("albums".to_owned())
            .spawn(move || look_at(&asked, &answers, &*awake))?;
        Ok(Self {
            pool: Pool::new(threads)?,
            cache: None,
            library: Library::default(),
            arrived: None,
            revision: 0,
            wake,
            looks,
            sender,
            news,
            tracks: Vec::new(),
            known: HashMap::new(),
            folders: HashMap::new(),
            changed: HashSet::new(),
            is_removed: false,
            analyses: 0,
            next: 0,
            waiting: 0,
            listing: 0,
            round: 0,
        })
    }

    /// Results are taken from here, and left here.
    pub fn with_cache(mut self, cache: Option<Cache>) -> Self {
        self.cache = cache;
        self
    }

    /// What makes this list again.
    pub fn library(&self) -> &Library {
        &self.library
    }

    /// Changes whenever the tracks, their results or their albums do.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The first of the tracks added last, once.
    pub fn arrived(&mut self) -> Option<TrackId> {
        self.arrived.take()
    }

    /// The files added from now on are analysed with this many threads.
    pub fn set_threads(&mut self, threads: Option<usize>) -> io::Result<()> {
        self.pool = Pool::new(threads)?;
        Ok(())
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn track(&self, id: TrackId) -> Option<&Track> {
        self.position(id).and_then(|at| self.tracks.get(at))
    }

    /// What is known of a folder as a whole, once all of its tracks are done.
    pub fn album(&self, folder: &Path) -> Option<&Arc<Album>> {
        self.folders.get(folder)?.album.as_ref()
    }

    pub fn progress(&self) -> Progress {
        Progress {
            done: self.tracks.len() - self.waiting,
            all: self.tracks.len(),
            listing: self.listing > 0,
        }
    }

    /// Adds files, and folders with everything inside. Those that are in the
    /// list already are left alone, unless they have no result.
    pub fn add(&mut self, paths: Vec<PathBuf>) {
        for path in &paths {
            let path = std::path::absolute(path).unwrap_or_else(|_| path.clone());
            self.library.add(path);
        }
        self.revision += 1;
        self.list(paths, false);
    }

    /// Makes the list of another time again, from what its folders hold now.
    pub fn restore(&mut self, library: Library) {
        if !library.added.is_empty() {
            self.list(library.added.clone(), true);
        }
        self.library = library;
        self.revision += 1;
    }

    fn list(&mut self, paths: Vec<PathBuf>, is_restored: bool) {
        let (sender, wake, round) = (self.sender.clone(), Arc::clone(&self.wake), self.round);
        self.listing += 1;
        std::thread::spawn(move || {
            let found = find_audio(&paths);
            let listed = |path: PathBuf, error| Listed {
                real: path.canonicalize().unwrap_or_else(|_| path.clone()),
                path,
                error,
            };
            let unreadable = found.unreadable.into_iter();
            let mut files: Vec<Listed> = unreadable
                .map(|(path, error)| listed(path, Some(error)))
                .collect();
            files.extend(found.files.into_iter().map(|path| listed(path, None)));
            // Nobody listens any more once the session has ended.
            let _ = sender.send(News::Listed {
                round,
                files,
                is_restored,
            });
            wake();
        });
    }

    /// Takes in what other threads have sent. Never waits.
    pub fn update(&mut self) {
        let mut is_new = std::mem::take(&mut self.is_removed);
        while let Ok(news) = self.news.try_recv() {
            is_new = true;
            match news {
                News::Listed {
                    round,
                    files,
                    is_restored,
                } if round == self.round => {
                    self.listing -= 1;
                    let mut first = None;
                    for file in files {
                        if !is_restored {
                            self.library.removed.remove(&file.real);
                        } else if self.library.removed.contains(&file.real) {
                            continue;
                        }
                        let id = self.start(file);
                        first.get_or_insert(id);
                    }
                    if !is_restored && first.is_some() {
                        self.arrived = first;
                    }
                }
                // Cancelled while it was read.
                News::Listed { .. } => {}
                News::Result {
                    id,
                    analysis,
                    result,
                } => self.finish(id, analysis, result),
                News::Album {
                    folder,
                    looked,
                    album,
                } => {
                    let folder = self.folders.get_mut(&folder);
                    // Its tracks may have changed since.
                    if let Some(folder) = folder.filter(|f| Arc::ptr_eq(&f.cancel, &looked)) {
                        folder.album = album.map(Arc::new);
                    }
                }
            }
        }
        self.revision += u64::from(is_new);
        if is_new && self.listing == 0 && !self.changed.is_empty() {
            self.look_at_folders();
        }
    }

    /// Asks for a look at the folders whose last track is done.
    fn look_at_folders(&mut self) {
        let mut tracks: HashMap<&Path, Vec<&Track>> = HashMap::new();
        for track in &self.tracks {
            if let Some(folder) = track.path.parent().filter(|f| self.changed.contains(*f)) {
                tracks.entry(folder).or_default().push(track);
            }
        }
        let left: HashSet<PathBuf> = tracks.keys().map(|folder| (*folder).to_owned()).collect();
        let is_waiting = |track: &&Track| matches!(track.state, TrackState::Waiting);
        let mut ready = Vec::new();
        for (folder, tracks) in tracks {
            if tracks.iter().any(is_waiting) {
                continue;
            }
            let is_done = |track: &&Track| !matches!(track.state, TrackState::Cancelled);
            let of = |track: &&Track| AlbumTrack {
                path: track.path.clone(),
                report: match &track.state {
                    TrackState::Done(report) => Some(Arc::clone(report)),
                    _ => None,
                },
            };
            let all = tracks.iter().all(is_done);
            let album = all.then(|| tracks.iter().map(of).collect::<Vec<_>>());
            ready.push((folder.to_owned(), album));
        }
        // The others have no track any more.
        self.changed.retain(|folder| left.contains(folder));
        for (folder, tracks) in ready {
            self.changed.remove(&folder);
            let Some(tracks) = tracks else {
                continue;
            };
            let cancel = Arc::new(AtomicBool::new(false));
            let known = Folder {
                cancel: Arc::clone(&cancel),
                album: None,
            };
            self.folders.insert(folder.clone(), known);
            let look = Look {
                folder,
                tracks,
                cancel,
            };
            let _ = self.looks.send(look);
        }
    }

    /// A track of the folder changed: what was known of the whole is not so
    /// any more.
    fn change(&mut self, path: &Path) {
        if let Some(folder) = path.parent() {
            self.folders.remove(folder);
            if !self.changed.contains(folder) {
                self.changed.insert(folder.to_owned());
            }
        }
    }

    fn start(&mut self, file: Listed) -> TrackId {
        let known = self.known.get(&file.real).copied();
        let again = known.and_then(|id| self.position(id));
        if let Some(track) = again.and_then(|at| self.tracks.get(at))
            && matches!(track.state, TrackState::Waiting | TrackState::Done(_))
        {
            return track.id;
        }
        // Through a link, its folder is not the one it has in the list.
        let track = again.and_then(|at| self.tracks.get(at));
        let path = track.map_or_else(|| file.path.clone(), |track| track.path.clone());
        self.change(&path);
        let id = known.unwrap_or(TrackId(self.next));
        self.analyses += 1;
        let analysis = self.analyses;
        let (state, job) = match file.error {
            Some(error) => {
                let error = Arc::new(OpenError::Io(error));
                (TrackState::NotOpened(error), None)
            }
            None => {
                let (sender, wake) = (self.sender.clone(), Arc::clone(&self.wake));
                let (path, cache) = (file.path.clone(), self.cache.clone());
                let work = move |cancel: &AtomicBool| {
                    let result = match &cache {
                        Some(cache) => cache.analyze(&path, cancel),
                        None => analyze(&path, cancel),
                    };
                    result.into()
                };
                let job = self.pool.run(work, move |result| {
                    let _ = sender.send(News::Result {
                        id,
                        analysis,
                        result,
                    });
                    wake();
                });
                self.waiting += 1;
                (TrackState::Waiting, Some(job))
            }
        };
        if let Some(track) = again.and_then(|at| self.tracks.get_mut(at)) {
            (track.state, track.job, track.analysis) = (state, job, analysis);
            return id;
        }
        self.next += 1;
        self.known.insert(file.real.clone(), id);
        self.tracks.push(Track {
            id,
            path: file.path,
            state,
            real: file.real,
            job,
            analysis,
        });
        id
    }

    fn finish(&mut self, id: TrackId, analysis: u64, result: JobResult) {
        let at = self.position(id);
        // A track that was removed or cancelled takes no result.
        let Some(track) = at.and_then(|at| self.tracks.get_mut(at)).filter(|track| {
            track.analysis == analysis && matches!(track.state, TrackState::Waiting)
        }) else {
            return;
        };
        track.job = None;
        match &result {
            JobResult::NotOpened(error) => {
                tracing::info!(%error, path = %track.path.display(), "not analysed");
            }
            JobResult::Crashed => tracing::error!(path = %track.path.display(), "crashed"),
            JobResult::Report(_) | JobResult::Cancelled => {}
        }
        track.state = match result {
            JobResult::Report(report) => TrackState::Done(Arc::from(report)),
            JobResult::NotOpened(error) => TrackState::NotOpened(Arc::new(error)),
            JobResult::Crashed => TrackState::Crashed,
            JobResult::Cancelled => TrackState::Cancelled,
        };
        self.waiting -= 1;
    }

    /// Takes a track off the list. The file is not touched.
    pub fn remove(&mut self, id: TrackId) {
        let Some(at) = self.position(id) else {
            return;
        };
        let track = self.tracks.remove(at);
        if let Some(job) = &track.job {
            job.cancel();
            self.waiting -= 1;
        }
        self.known.remove(&track.real);
        self.library.remove(&track.path, &track.real);
        self.revision += 1;
        self.change(&track.path);
        self.is_removed = true;
        (self.wake)();
    }

    /// Stops what is not finished. Its files stay in the list.
    pub fn cancel(&mut self) {
        self.revision += 1;
        self.round += 1;
        self.listing = 0;
        self.waiting = 0;
        for track in &mut self.tracks {
            if let Some(job) = track.job.take() {
                job.cancel();
                track.state = TrackState::Cancelled;
            }
        }
    }

    /// Empties the list.
    pub fn clear(&mut self) {
        self.cancel();
        self.library = Library::default();
        self.arrived = None;
        self.tracks.clear();
        self.known.clear();
        self.folders.clear();
        self.changed.clear();
    }

    fn position(&self, id: TrackId) -> Option<usize> {
        self.tracks.binary_search_by_key(&id, |track| track.id).ok()
    }
}

/// Looks at folders until the session ends.
fn look_at(asked: &Receiver<Look>, answers: &Sender<News>, wake: &(dyn Fn() + Send + Sync)) {
    for look in asked {
        let Look {
            folder,
            tracks,
            cancel,
        } = look;
        // An error of the application costs one album, not all that follow.
        let work = || {
            let goes_on = !cancel.load(Ordering::Relaxed) && is_whole(&folder, &tracks);
            goes_on.then(|| album(&folder, &tracks, &cancel)).flatten()
        };
        let album = catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|_| {
            tracing::error!(path = %folder.display(), "the look at a folder crashed");
            None
        });
        let looked = cancel;
        let _ = answers.send(News::Album {
            folder,
            looked,
            album,
        });
        wake();
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.cancel();
    }
}
