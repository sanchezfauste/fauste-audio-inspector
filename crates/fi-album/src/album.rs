//! The tracks of a folder as one album: what its papers say, and which
//! tracks are not like the rest.

use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::hash::Hash;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_analysis::Report;
use fi_decode::{by_name, is_audio};
use fi_dsp::{Crc32, crc32_combine, crc32_of_zeros};
use fi_model::{
    Codec, Comparison, Integrity, Level, RipVerdict, SampleFormat, TrackSums, compare_tracks,
    is_cut_at_end,
};
use md5::{Digest, Md5};

use crate::paper::{FileHash, FileSum, Paper, PaperError, is_paper, read_paper};

const SECTOR_BYTES: u64 = 2352;

#[derive(Debug)]
pub struct Album {
    pub folder: PathBuf,
    /// In the order of their names.
    pub tracks: Vec<AlbumTrack>,
    /// In order of their names.
    pub papers: Vec<Checked>,
    pub coherence: Coherence,
    /// D9: the tracks, by position, whose sound is cut at the end and does not
    /// go on in the next one.
    pub cut_at_end: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct AlbumTrack {
    pub path: PathBuf,
    /// `None` if the file could not be opened.
    pub report: Option<Arc<Report>>,
    /// The report is from another time, and the file was not read again.
    pub is_kept: bool,
}

/// A paper, and how it compares with the audio.
#[derive(Debug)]
pub struct Checked {
    pub path: PathBuf,
    /// Whether its sums are those of files, which change with their tags, and
    /// not those of the audio.
    pub is_of_files: bool,
    pub result: Result<Comparison, PaperError>,
}

impl Album {
    /// Whether some audio is not what a paper says.
    pub fn differs(&self) -> bool {
        self.papers.iter().any(|paper| {
            let result = paper.result.as_ref();
            !paper.is_of_files && result.is_ok_and(|result| !result.differing.is_empty())
        })
    }
}

/// Whether the tracks are all the audio files of a folder. An album is only
/// judged whole.
pub fn is_whole(folder: &Path, tracks: &[AlbumTrack]) -> bool {
    let names: HashSet<_> = tracks.iter().filter_map(|t| t.path.file_name()).collect();
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut files = files.map(|entry| entry.path());
    files.all(|path| {
        let is_track = path.file_name().is_some_and(|name| names.contains(name));
        is_track || !is_audio(&path) || !path.is_file()
    })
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

/// Looks at a folder whose tracks have been analysed. Reads its
/// papers, and the files again if a paper has sums of whole files. `None`
/// when `cancel` was set.
pub fn album(folder: &Path, tracks: &[AlbumTrack], cancel: &AtomicBool) -> Option<Album> {
    let mut tracks = tracks.to_vec();
    tracks.sort_by(|a, b| by_name(&a.path, &b.path));
    let tracks = tracks.as_slice();
    let mut papers: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| is_paper(path) && path.is_file())
        .collect();
    papers.sort();
    let papers: Vec<(PathBuf, Result<Paper, PaperError>)> = papers
        .into_iter()
        .map(|path| (path.clone(), read_paper(&path)))
        // The log of something else.
        .filter(|(_, paper)| !matches!(paper, Err(PaperError::NoSums)))
        .collect();
    let sums = tracks.iter().map(|track| track.report.as_ref()?.sums);
    let sums: Vec<Option<TrackSums>> = sums.collect();
    // First what each one matches, so that a track of one is not said to
    // differ from another.
    let matched: Vec<Vec<usize>> = papers
        .iter()
        .map(|(_, paper)| match paper {
            Ok(paper) if paper.files.is_empty() => check_audio(paper, &sums, &[]).matched,
            _ => Vec::new(),
        })
        .collect();
    let mut checked = Vec::new();
    let mut hashes = Hashes::default();
    for (n, (path, paper)) in papers.into_iter().enumerate() {
        let others = matched.iter().enumerate().filter(|(other, _)| *other != n);
        let known: Vec<usize> = others.flat_map(|(_, at)| at).copied().collect();
        let is_of_file = |file: &FileSum| !matches!(file.hash, FileHash::AudioMd5(_));
        checked.push(Checked {
            path,
            is_of_files: paper.as_ref().is_ok_and(|p| p.files.iter().any(is_of_file)),
            result: match paper {
                Err(error) => Err(error),
                Ok(paper) if paper.files.is_empty() => Ok(check_audio(&paper, &sums, &known)),
                Ok(paper) => Ok(check_files(&paper.files, tracks, &mut hashes, cancel)?),
            },
        });
    }
    Some(Album {
        folder: folder.to_owned(),
        tracks: tracks.to_vec(),
        papers: checked,
        coherence: coherence(tracks),
        cut_at_end: cut_at_end(tracks),
    })
}

fn check_audio(paper: &Paper, sums: &[Option<TrackSums>], known: &[usize]) -> Comparison {
    let mut result = compare_tracks(sums, &paper.tracks, known);
    let whole: Option<Vec<TrackSums>> = sums.iter().copied().collect();
    let whole = whole.filter(|whole| !whole.is_empty() && paper.disc_crc.is_some());
    match whole.map(|whole| is_disc(paper, &whole)) {
        Some(true) => {
            let confidence = result.confidence;
            result = Comparison {
                verdict: RipVerdict::Matches,
                matched: (0..sums.len()).collect(),
                confidence,
                ..Comparison::nothing()
            };
        }
        Some(false)
            if matches!(
                result.verdict,
                RipVerdict::NothingToCompare | RipVerdict::NotFound
            ) =>
        {
            result.verdict = RipVerdict::DiscDiffers;
        }
        _ => {}
    }
    result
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
    let mut result = Comparison::nothing();
    // The sums of each name. It may come with a folder, in the way of either
    // system, and be that of tracks of several discs.
    let mut by_name: HashMap<String, Vec<(&str, FileHash)>> = HashMap::new();
    let mut names = HashSet::new();
    let mut missing = 0;
    for track in tracks {
        names.insert(name_of(&track.path));
    }
    for sum in sums {
        let name = sum.name.rsplit(['/', '\\']).next().unwrap_or(&sum.name);
        let folder = sum.name.strip_suffix(name).unwrap_or_default();
        let lower = name.to_lowercase();
        // Sums of covers and texts are not the business of the album.
        if names.contains(&lower) {
            let entry = (folder, sum.hash);
            let all = by_name.entry(lower).or_default();
            if !all.contains(&entry) {
                all.push(entry);
            }
        } else if is_audio(Path::new(name)) {
            missing += 1;
            result.missing.push(missing);
        }
    }
    for (at, track) in tracks.iter().enumerate() {
        let Some(sums) = by_name.get(&name_of(&track.path)) else {
            result.extra.push(at);
            continue;
        };
        let mut answers = Vec::new();
        for (_, hash) in sums {
            answers.push(hashes.is_same(track, *hash, cancel)?);
        }
        if answers.contains(&Some(true)) {
            result.matched.push(at);
        } else if let [Some(false)] = answers.as_slice() {
            result.differing.push(at);
        } else {
            // With several of the same name, which one it should be is not
            // known.
            result.not_compared.push(at);
        }
    }
    // A list of damaged files is still theirs.
    let states = |at: &usize| {
        let track = tracks.get(*at)?;
        let stated = audio_md5(&track.path)?;
        let sums = by_name.get(&name_of(&track.path))?;
        let is_stated = |hash: &FileHash| matches!(hash, FileHash::AudioMd5(sum) if *sum == stated);
        Some(sums.iter().any(|(_, hash)| is_stated(hash)))
    };
    let is_theirs = result.differing.iter().any(|at| states(at) == Some(true));
    result.verdict = match (result.matched.is_empty(), result.differing.is_empty()) {
        (true, true) => RipVerdict::NothingToCompare,
        (_, true) => RipVerdict::Matches,
        (true, false) if !is_theirs => RipVerdict::OtherAudio,
        (_, false) => RipVerdict::Differs,
    };
    Some(result)
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().to_lowercase()
}

/// The sums of whole files, worked out once for each.
#[derive(Default)]
struct Hashes(HashMap<PathBuf, Option<([u8; 16], u32)>>);

impl Hashes {
    /// The outer `None` is for a cancelled reading, the inner one for a file
    /// that cannot be compared.
    fn is_same(
        &mut self,
        track: &AlbumTrack,
        hash: FileHash,
        cancel: &AtomicBool,
    ) -> Option<Option<bool>> {
        let path = track.path.as_path();
        if let FileHash::AudioMd5(wanted) = hash {
            return Some(is_audio_same(track, wanted));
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

/// Whether the audio of a FLAC is that of a sum. The one that the file states
/// says so only when the analysis found the audio to be what it states.
fn is_audio_same(track: &AlbumTrack, wanted: [u8; 16]) -> Option<bool> {
    if audio_md5(&track.path)? != wanted {
        return Some(false);
    }
    match track.report.as_ref()?.integrity {
        Integrity::Intact => Some(true),
        Integrity::Damaged => Some(false),
        Integrity::CannotBeVerified => None,
    }
}

/// The MD5 that a FLAC states for its audio.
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

fn cut_at_end(tracks: &[AlbumTrack]) -> Vec<usize> {
    let is_cut = |at: &usize| {
        let track = tracks.get(*at)?.report.as_ref()?;
        // A next track that is lossy or did not open may start with sound.
        let next = match tracks.get(at + 1) {
            Some(next) => Some(next.report.as_ref()?.damage.as_ref()?),
            None => None,
        };
        // Audio that is missing at the end is reported as such.
        let is_whole = track.integrity != Integrity::Damaged;
        Some(is_whole && is_cut_at_end(track.damage.as_ref()?, next))
    };
    let all = 0..tracks.len();
    all.filter(|at| is_cut(at) == Some(true)).collect()
}

fn coherence(tracks: &[AlbumTrack]) -> Coherence {
    let reports: Vec<Option<&Report>> =
        tracks.iter().map(|track| track.report.as_deref()).collect();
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
        (
            Odd::Codec,
            odd(reports.iter().map(|r| r.as_ref().map(codec))),
        ),
        (
            Odd::SampleRate,
            odd(reports.iter().map(|r| r.map(|r| r.info.sample_rate))),
        ),
        (
            Odd::Bits,
            odd(reports.iter().map(|r| r.as_ref().and_then(bits))),
        ),
        (
            Odd::LossyOrigin,
            odd(reports.iter().map(|r| r.as_ref().and_then(origin))),
        ),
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
