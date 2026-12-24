//! The private list of reference recordings.

use std::collections::HashMap;
use std::path::PathBuf;

/// Where a recording comes from (spec §6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// A CD rip that matches an independent database.
    Verified,
    /// Published as lossless by its author, under a free licence.
    Free,
    Synthetic,
    /// Only for exploration: never counted as genuine.
    Unknown,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Free => "free",
            Self::Synthetic => "synthetic",
            Self::Unknown => "unknown",
        }
    }

    fn named(name: &str) -> Option<Self> {
        [Self::Verified, Self::Free, Self::Synthetic, Self::Unknown]
            .into_iter()
            .find(|class| class.name() == name)
    }
}

/// Whole albums belong to one of the two sets (spec §6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Set {
    /// Thresholds are chosen on these.
    Tuning,
    /// Thresholds are judged on these, once.
    HeldOut,
}

impl Set {
    pub fn name(self) -> &'static str {
        match self {
            Self::Tuning => "tuning",
            Self::HeldOut => "held-out",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub album: u32,
    /// Within its album, from 1.
    pub number: u32,
    pub class: Class,
    pub path: PathBuf,
}

impl Track {
    pub fn set(&self) -> Set {
        if self.album.is_multiple_of(2) {
            Set::Tuning
        } else {
            Set::HeldOut
        }
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("line {0} of the manifest is not `album number, class, path`, separated by tabs")]
pub struct ManifestError(usize);

/// Reads a manifest: album number, class and path on each line, separated by
/// tabs.
pub fn manifest(text: &str) -> Result<Vec<Track>, ManifestError> {
    let mut seen: HashMap<u32, u32> = HashMap::new();
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(n, line)| {
            let mut fields = line.splitn(3, '\t');
            let mut next = || fields.next().ok_or(ManifestError(n + 1));
            let (album, class, path) = (next()?, next()?, next()?);
            let album = album.parse().map_err(|_| ManifestError(n + 1))?;
            let number = seen.entry(album).or_default();
            *number += 1;
            Ok(Track {
                album,
                number: *number,
                class: Class::named(class).ok_or(ManifestError(n + 1))?,
                path: path.into(),
            })
        })
        .collect()
}
