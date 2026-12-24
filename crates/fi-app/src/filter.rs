//! Which tracks of the list are on show.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use fi_album::Album;
use fi_analysis::Report;
use fi_model::{Finding, Headline};

use crate::session::{Session, Track, TrackId, TrackState};

/// What a person wants to see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Show {
    #[default]
    All,
    /// Damaged, of an unusual origin, or not what its log says.
    Attention,
    /// With places that may be damage.
    Listen,
    /// Without an answer.
    NotAssessed,
}

/// What a track has from its album.
#[derive(Debug, Clone, Copy, Default)]
pub struct InAlbum {
    /// It is not the audio that a log or checksum of the album tells of.
    pub differs: bool,
    pub is_cut: bool,
}

impl Show {
    pub const EVERY: [Self; 4] = [Self::All, Self::Attention, Self::Listen, Self::NotAssessed];

    pub fn includes(self, state: &TrackState, album: InAlbum) -> bool {
        let report = match state {
            TrackState::Done(report) => Some(report),
            _ => None,
        };
        let headline = report.map(|report| report.headline);
        match self {
            Self::All => true,
            Self::Attention => {
                let unusual = matches!(
                    headline,
                    Some(Headline::Damaged | Headline::AlmostCertain | Headline::Suspicious)
                );
                unusual || album.differs
            }
            Self::Listen => album.is_cut || report.is_some_and(|report| has_places(report)),
            Self::NotAssessed => match state {
                TrackState::Waiting => false,
                TrackState::Done(_) => headline == Some(Headline::NotAssessed),
                TrackState::NotOpened(_) | TrackState::Crashed | TrackState::Cancelled => true,
            },
        }
    }
}

fn has_places(report: &Report) -> bool {
    report.damage.as_ref().is_some_and(|damage| {
        let found = [damage.dropouts(), damage.stuck(), damage.clicks()];
        found.iter().any(|f| matches!(f, Finding::Places(_)))
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filter {
    pub show: Show,
    /// Words of the name of the file or of its folder.
    pub name: String,
}

/// The tracks on show, with those of a folder together.
#[derive(Debug, Clone, Default)]
pub struct Picked {
    pub tracks: Vec<TrackId>,
    /// How many tracks with such a name each of [`Show::EVERY`] has.
    pub counts: [usize; 4],
}

impl Filter {
    pub fn pick(&self, session: &Session) -> Picked {
        let words = self.name.to_lowercase();
        let words: Vec<&str> = words.split_whitespace().collect();
        let mut counts = [0; 4];
        let mut folders: HashMap<Option<&Path>, (usize, Special)> = HashMap::new();
        let mut picked: Vec<(usize, TrackId)> = Vec::new();
        for track in session.tracks() {
            let folder = track.path.parent();
            let place = folders.len();
            let (place, special) = folders.entry(folder).or_insert_with(|| {
                let album = folder.and_then(|folder| session.album(folder));
                (place, Special::of(album.map(|album| &**album)))
            });
            if !is_named(track, &words) {
                continue;
            }
            let album = special.track(&track.path);
            for (show, count) in Show::EVERY.iter().zip(&mut counts) {
                *count += usize::from(show.includes(&track.state, album));
            }
            if self.show.includes(&track.state, album) {
                picked.push((*place, track.id));
            }
        }
        picked.sort_unstable();
        Picked {
            tracks: picked.into_iter().map(|(_, id)| id).collect(),
            counts,
        }
    }
}

fn is_named(track: &Track, words: &[&str]) -> bool {
    if words.is_empty() {
        return true;
    }
    let folder = track.path.parent().and_then(Path::file_name);
    let names = [folder, track.path.file_name()];
    let names = names.map(|name| name.unwrap_or_default().to_string_lossy().to_lowercase());
    let has = |word: &&str| names.iter().any(|name| name.contains(*word));
    words.iter().all(has)
}

/// The tracks of an album that something is said about.
#[derive(Default)]
struct Special<'a> {
    differ: HashSet<&'a Path>,
    cut: HashSet<&'a Path>,
}

impl<'a> Special<'a> {
    fn of(album: Option<&'a Album>) -> Self {
        let Some(album) = album else {
            return Self::default();
        };
        let path = |at: &usize| album.tracks.get(*at).map(|track| track.path.as_path());
        let papers = album.papers.iter().filter(|paper| !paper.is_of_files);
        let results = papers.filter_map(|paper| paper.result.as_ref().ok());
        Self {
            differ: results
                .flat_map(|r| &r.differing)
                .filter_map(path)
                .collect(),
            cut: album.cut_at_end.iter().filter_map(path).collect(),
        }
    }

    fn track(&self, path: &Path) -> InAlbum {
        InAlbum {
            differs: self.differ.contains(path),
            is_cut: self.cut.contains(path),
        }
    }
}
