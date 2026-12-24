//! The tracks of a folder as one album: what its papers say, and which
//! tracks are not like the rest.

use std::collections::HashMap;
use std::fmt::Write;
use std::hash::Hash;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_analysis::Report;
use fi_dsp::{Crc32, crc32_combine, crc32_of_zeros};
use fi_model::{Codec, Comparison, Level, RipVerdict, SampleFormat, TrackSums, compare_tracks};
use md5::{Digest, Md5};

use crate::paper::{FileHash, FileSum, Paper, PaperError, is_paper, read_paper};

const SECTOR_BYTES: u64 = 2352;

#[derive(Debug)]
pub struct Album {
    pub folder: PathBuf,
    /// In the order given.
    pub tracks: Vec<AlbumTrack>,
    /// In order of their names.
    pub papers: Vec<Checked>,
    pub coherence: Coherence,
}

#[derive(Debug, Clone)]
pub struct AlbumTrack {
    pub path: PathBuf,
    pub report: Arc<Report>,
}

/// A paper, and how it compares with the audio.
#[derive(Debug)]
pub struct Checked {
    pub path: PathBuf,
    pub result: Result<(Comparison, RipVerdict), PaperError>,
}

/// The tracks, by position, that are not like most of the album.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Coherence {
    pub odd: Vec<(Odd, Vec<usize>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Odd {
    Codec,
    SampleRate,
    Bits,
    /// Its result about a lossy origin.
    LossyOrigin,
}

/// Looks at a folder whose tracks have been analysed, in order. Reads its
/// papers, and the files again if a paper has sums of whole files. `None`
/// when `cancel` was set.
pub fn album(folder: &Path, tracks: &[AlbumTrack], cancel: &AtomicBool) -> Option<Album> {
    let mut papers: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| is_paper(path) && path.is_file())
        .collect();
    papers.sort();
    let mut checked = Vec::new();
    let mut hashes = Hashes::default();
    for path in papers {
        let result = match read_paper(&path) {
            // The log of something else.
            Err(PaperError::NoSums) => continue,
            Err(error) => Err(error),
            Ok(paper) => Ok(check(&paper, tracks, &mut hashes, cancel)?),
        };
        checked.push(Checked { path, result });
    }
    Some(Album {
        folder: folder.to_owned(),
        tracks: tracks.to_vec(),
        papers: checked,
        coherence: coherence(tracks),
    })
}

fn check(
    paper: &Paper,
    tracks: &[AlbumTrack],
    hashes: &mut Hashes,
    cancel: &AtomicBool,
) -> Option<(Comparison, RipVerdict)> {
    if !paper.files.is_empty() {
        let result = check_files(&paper.files, tracks, hashes, cancel)?;
        let verdict = result.verdict();
        return Some((result, verdict));
    }
    let sums: Vec<Option<TrackSums>> = tracks.iter().map(|track| track.report.sums).collect();
    let whole: Option<Vec<TrackSums>> = sums.iter().copied().collect();
    let whole = whole.filter(|whole| !whole.is_empty());
    let is_disc = whole.map(|whole| is_disc(paper, &whole));
    if is_disc == Some(true) {
        let result = Comparison {
            matched: tracks.len(),
            confidence: compare_tracks(&sums, &paper.tracks).confidence,
            ..Comparison::default()
        };
        return Some((result, RipVerdict::Matches));
    }
    let result = compare_tracks(&sums, &paper.tracks);
    let verdict = match result.verdict() {
        RipVerdict::NothingToCompare if is_disc == Some(false) && paper.disc_crc.is_some() => {
            RipVerdict::DiscDiffers
        }
        verdict => verdict,
    };
    Some((result, verdict))
}

/// Whether the tracks, one after another, are the disc of the paper. What
/// comes before the first one is usually silence.
fn is_disc(paper: &Paper, tracks: &[TrackSums]) -> bool {
    let (mut crc, mut without_nulls) = (0, 0);
    let mut frames = 0;
    for track in tracks {
        crc = crc32_combine(crc, track.crc, track.frames * 4);
        frames += track.frames;
        let len = track.bytes_without_nulls;
        without_nulls = crc32_combine(without_nulls, track.crc_without_nulls, len);
    }
    let silence = crc32_of_zeros(u64::from(paper.first_sector) * SECTOR_BYTES);
    let after_silence = crc32_combine(silence, crc, frames * 4);
    let all = [crc, after_silence, without_nulls];
    let is = |sum: Option<u32>| sum.is_some_and(|sum| all.contains(&sum));
    is(paper.disc_crc) || paper.disc_crc_without_nulls == Some(without_nulls)
}

fn check_files(
    sums: &[FileSum],
    tracks: &[AlbumTrack],
    hashes: &mut Hashes,
    cancel: &AtomicBool,
) -> Option<Comparison> {
    let mut result = Comparison::default();
    let mut named = vec![false; tracks.len()];
    for (number, sum) in (1..).zip(sums) {
        // The name may come with a folder, in the way of either system.
        let name = sum.name.rsplit(['/', '\\']).next().unwrap_or(&sum.name);
        let is_named = |track: &AlbumTrack| {
            let file = track.path.file_name().unwrap_or_default().to_string_lossy();
            file.to_lowercase() == name.to_lowercase()
        };
        let Some(at) = tracks.iter().position(is_named) else {
            // Sums of covers and texts are not the business of the album.
            if fi_decode::is_audio(Path::new(name)) {
                result.missing.push(number);
            }
            continue;
        };
        let Some(track) = tracks.get(at) else {
            continue;
        };
        if let Some(named) = named.get_mut(at) {
            *named = true;
        }
        match hashes.is_same(&track.path, sum.hash, cancel)? {
            Some(true) => result.matched += 1,
            Some(false) => result.differing.push(at),
            None => result.not_compared.push(at),
        }
    }
    let unnamed = named.iter().enumerate().filter(|(_, named)| !**named);
    result.extra = unnamed.map(|(at, _)| at).collect();
    Some(result)
}

/// The sums of whole files, worked out once for each.
#[derive(Default)]
struct Hashes(HashMap<PathBuf, Option<([u8; 16], u32)>>);

impl Hashes {
    /// The outer `None` is for a cancelled reading, the inner one for a file
    /// that cannot be compared.
    fn is_same(
        &mut self,
        path: &Path,
        hash: FileHash,
        cancel: &AtomicBool,
    ) -> Option<Option<bool>> {
        if let FileHash::AudioMd5(wanted) = hash {
            return Some(audio_md5(path).map(|md5| md5 == wanted));
        }
        let sums = match self.0.get(path) {
            Some(sums) => *sums,
            None => {
                let sums = file_sums(path, cancel)?;
                self.0.insert(path.to_owned(), sums);
                sums
            }
        };
        Some(sums.map(|(md5, crc)| match hash {
            FileHash::Md5(wanted) => md5 == wanted,
            FileHash::Crc32(wanted) => crc == wanted,
            FileHash::AudioMd5(_) => false,
        }))
    }
}

fn file_sums(path: &Path, cancel: &AtomicBool) -> Option<Option<([u8; 16], u32)>> {
    let Ok(mut file) = std::fs::File::open(path) else {
        return Some(None);
    };
    let (mut md5, mut crc) = (Md5::new(), Crc32::default());
    let mut block = vec![0; 1 << 18];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        match file.read(&mut block) {
            Ok(0) => return Some(Some((md5.finalize().into(), crc.value()))),
            Ok(len) => {
                let bytes = block.get(..len).unwrap_or_default();
                md5.update(bytes);
                crc.update(bytes);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Some(None),
        }
    }
}

/// The MD5 that a FLAC states for its audio. The analysis has checked it.
fn audio_md5(path: &Path) -> Option<[u8; 16]> {
    let mut start = [0; 42];
    std::fs::File::open(path)
        .ok()?
        .read_exact(&mut start)
        .ok()?;
    let (mark, rest) = start.split_first_chunk::<4>()?;
    let (_, md5) = rest.split_last_chunk::<16>()?;
    (mark == b"fLaC" && *md5 != [0; 16]).then_some(*md5)
}

fn coherence(tracks: &[AlbumTrack]) -> Coherence {
    let reports: Vec<&Report> = tracks.iter().map(|track| track.report.as_ref()).collect();
    let codec = |report: &&Report| {
        let mut name = String::new();
        match &report.info.codec {
            Codec::Other(other) => name.push_str(other),
            codec => write!(name, "{codec:?}").unwrap_or_default(),
        }
        name
    };
    let bits = |report: &&Report| match report.info.format {
        Some(SampleFormat::Int { bits }) => Some(bits),
        Some(SampleFormat::Float) => Some(0),
        None => None,
    };
    // Only what was assessed can be unlike the rest.
    let origin = |report: &&Report| match report.lossy_origin {
        Level::NotAssessed(_) => None,
        Level::NoIndications => Some(false),
        Level::Suspicious | Level::AlmostCertain => Some(true),
    };
    let all = [
        (Odd::Codec, odd(reports.iter().map(codec).map(Some))),
        (
            Odd::SampleRate,
            odd(reports.iter().map(|r| Some(r.info.sample_rate))),
        ),
        (Odd::Bits, odd(reports.iter().map(bits))),
        (Odd::LossyOrigin, odd(reports.iter().map(origin))),
    ];
    Coherence {
        odd: all.into_iter().filter(|(_, odd)| !odd.is_empty()).collect(),
    }
}

/// The positions whose value is not that of most. Without a clear majority
/// there is nothing to be unlike.
fn odd<T: Eq + Hash>(values: impl Iterator<Item = Option<T>>) -> Vec<usize> {
    let mut by_value: HashMap<T, Vec<usize>> = HashMap::new();
    let mut known = 0;
    for (at, value) in values.enumerate() {
        if let Some(value) = value {
            known += 1;
            by_value.entry(value).or_default().push(at);
        }
    }
    let mut groups: Vec<Vec<usize>> = by_value.into_values().collect();
    groups.sort_by_key(|group| std::cmp::Reverse(group.len()));
    let is_clear = groups
        .first()
        .is_some_and(|most| most.len() * 3 >= known * 2);
    if !is_clear {
        return Vec::new();
    }
    let mut odd: Vec<usize> = groups.into_iter().skip(1).flatten().collect();
    odd.sort_unstable();
    odd
}
