//! Reading rip logs and checksum files. They come in the language and the
//! encoding of whoever made them, so they are read by their shape.

use std::collections::HashMap;
use std::io::{self, Read};
use std::ops::Range;
use std::path::{Path, PathBuf};

use fi_model::{ArEntry, ArVersion, PaperTrack};
use thiserror::Error;

/// A log takes some kilobytes.
const LARGEST: u64 = 4 << 20;

/// Ten full discs.
const MOST_TRACKS: usize = 1000;

/// The frames in a sector of a CD.
const SECTOR_FRAMES: u64 = 588;

/// What a file next to an album says about its audio.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Paper {
    pub path: PathBuf,
    /// In the order of the paper. A number comes again if it speaks of several
    /// discs, or if a track was ripped twice.
    pub tracks: Vec<PaperTrack>,
    /// CRC-32 of the whole disc.
    pub disc_crc: Option<u32>,
    pub disc_crc_without_nulls: Option<u32>,
    /// Where the first track starts, in sectors. What comes before is in the
    /// sum of the disc, but in no track.
    pub first_sector: u32,
    /// Sums of files, by name.
    pub files: Vec<FileSum>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSum {
    pub name: String,
    pub hash: FileHash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileHash {
    /// Of the file.
    Md5([u8; 16]),
    /// Of the audio in a FLAC.
    AudioMd5([u8; 16]),
    /// Of the file.
    Crc32(u32),
}

#[derive(Debug, Error)]
pub enum PaperError {
    #[error("the file could not be read: {0}")]
    Io(#[from] io::Error),
    #[error("the file is too large to be a log")]
    TooLarge,
    #[error("the file is not text")]
    NotText,
    #[error("the file holds no checksum")]
    NoSums,
}

/// Whether a file may be a paper, by its name.
pub fn is_paper(path: &Path) -> bool {
    let kinds = ["log", "accurip", "md5", "ffp", "sfv"];
    path.extension()
        .is_some_and(|name| kinds.iter().any(|kind| name.eq_ignore_ascii_case(kind)))
}

pub fn read_paper(path: &Path) -> Result<Paper, PaperError> {
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path)?;
    file.take(LARGEST + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LARGEST {
        return Err(PaperError::TooLarge);
    }
    parse(path, &bytes)
}

/// Reads the contents of a paper.
pub fn parse(path: &Path, bytes: &[u8]) -> Result<Paper, PaperError> {
    let text = decode(bytes);
    if text.contains('\0') {
        return Err(PaperError::NotText);
    }
    let is = |kind: &str| {
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(kind))
    };
    let mut paper = if is("log") {
        log(&text)
    } else if is("accurip") {
        accurip(&text)
    } else {
        files(&text)
    };
    paper.path = path.to_owned();
    paper.tracks.retain(|track| {
        let PaperTrack {
            crc,
            crc_without_nulls,
            accuraterip,
            ctdb,
            ..
        } = track;
        crc.is_some() || crc_without_nulls.is_some() || !accuraterip.is_empty() || ctdb.is_some()
    });
    let empty = paper.tracks.is_empty() && paper.files.is_empty() && paper.disc_crc.is_none();
    if empty {
        Err(PaperError::NoSums)
    } else {
        Ok(paper)
    }
}

/// Unicode by its mark or by being valid UTF-8. Anything else is an old code
/// page: its letters may come out wrong, but not its figures.
fn decode(bytes: &[u8]) -> String {
    let wide = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| unit(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => match str::from_utf8(bytes) {
            Ok(text) => text.to_owned(),
            Err(_) => bytes.iter().map(|byte| char::from(*byte)).collect(),
        },
    }
}

fn sum(text: &str) -> Option<u32> {
    let is_sum = text.len() == 8 && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    is_sum.then(|| u32::from_str_radix(text, 16).ok()).flatten()
}

fn md5(text: &str) -> Option<[u8; 16]> {
    let is_md5 = text.len() == 32 && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    let whole = is_md5
        .then(|| u128::from_str_radix(text, 16).ok())
        .flatten();
    whole.map(u128::to_be_bytes)
}

/// What stands between brackets, in order.
fn bracketed(line: &str) -> impl Iterator<Item = &str> {
    let after = line.split('[').skip(1);
    after.filter_map(|rest| rest.split_once(']').map(|(inside, _)| inside.trim()))
}

/// The first number in a text.
fn number(text: &str) -> Option<u32> {
    let digits = text.trim_start_matches(|c: char| !c.is_ascii_digit());
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    digits.get(..end)?.parse().ok()
}

/// The number of a track, which is at most 99.
fn track_number(text: &str) -> Option<u32> {
    let is_number = !text.is_empty() && text.len() <= 2;
    let number: u32 = is_number.then(|| text.parse().ok()).flatten()?;
    (number > 0).then_some(number)
}

impl Paper {
    fn track(&mut self, number: u32) -> &mut PaperTrack {
        let at = match self.tracks.iter().position(|track| track.number == number) {
            Some(at) => at,
            None => {
                self.tracks.push(PaperTrack {
                    number,
                    ..PaperTrack::default()
                });
                self.tracks.len() - 1
            }
        };
        // It is there: it was found, or it has just been added.
        #[allow(clippy::indexing_slicing)]
        &mut self.tracks[at]
    }
}

fn log(text: &str) -> Paper {
    let mut paper = Paper::default();
    // How long each track is, from the table of contents.
    let mut lengths = HashMap::new();
    let mut disc_crcs = Vec::new();
    // Whether the lines speak of the last track.
    let mut in_track = false;
    // A kind of log whose headings are `1:`, with other sums among its CRCs.
    let mut is_nested = false;
    for line in text.lines() {
        if let Some((number, sectors)) = contents(line) {
            if number == 1 {
                lengths.clear();
                paper.first_sector = sectors.start;
            }
            lengths.insert(
                number,
                u64::from(sectors.end - sectors.start) * SECTOR_FRAMES,
            );
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let starts = !line.starts_with(char::is_whitespace);
        let heading = match words.as_slice() {
            [_, second] if starts => track_number(second),
            [only] if !starts => {
                let number = only.strip_suffix(':').and_then(track_number);
                is_nested |= number.is_some();
                number
            }
            _ => None,
        };
        if let Some(number) = heading {
            if paper.tracks.len() >= MOST_TRACKS {
                break;
            }
            paper.tracks.push(PaperTrack {
                number,
                frames: lengths.get(&number).copied(),
                ..PaperTrack::default()
            });
            in_track = true;
            continue;
        }
        if starts && !words.is_empty() {
            in_track = false;
            // A line of the summary at the end.
            if let Some(number) = words.get(1).and_then(|second| track_number(second))
                && let Some(entry) = accuraterip(line)
                && paper.tracks.len() < MOST_TRACKS
            {
                paper.summary(number, entry);
            }
            continue;
        }
        let last = words.last().and_then(|word| sum(word));
        let track = paper.tracks.last_mut().filter(|_| in_track);
        if let (Some(sum), true) = (last, line.contains("CRC")) {
            let is_other = is_nested && !line.contains("Copy CRC");
            match track {
                _ if is_other => {}
                Some(track) if line.contains("(skip zero)") => track.crc_without_nulls = Some(sum),
                Some(track) => track.crc = Some(sum),
                None => disc_crcs.push(sum),
            }
        } else if let Some(track) = track
            && let Some(entry) = accuraterip(line).or_else(|| signature(line, last))
        {
            track.accuraterip.push(entry);
        }
    }
    // The test and the copy. More are not those of one disc.
    if disc_crcs.len() <= 2 {
        paper.disc_crc = disc_crcs.pop();
    }
    paper
}

/// `2 | 3:04.37 | 3:17.00 | 13837 | 28611`, a row of the table of contents.
fn contents(line: &str) -> Option<(u32, Range<u32>)> {
    let cells: Vec<&str> = line.split('|').map(str::trim).collect();
    let [number, _, _, start, end] = cells.as_slice() else {
        return None;
    };
    let (start, end): (u32, u32) = (start.parse().ok()?, end.parse().ok()?);
    // Both are in the track. A disc has fewer than a million sectors.
    let is_possible = start <= end && end < 1_000_000;
    is_possible.then_some((track_number(number)?, start..end + 1))
}

/// `… (confidence 17)  [91658A66]  (AR v1)`. With a second sum, that of the
/// database, nobody had the same rip.
fn accuraterip(line: &str) -> Option<ArEntry> {
    let mut sums = bracketed(line).map(sum);
    let sum = sums.next()??;
    let is_shared = sums.next().is_none();
    let (_, inside) = line.split_once('(')?;
    let (inside, _) = inside.split_once(')')?;
    let version = if line.contains("(AR v2)") {
        Some(ArVersion::V2)
    } else if line.contains("(AR v1)") {
        Some(ArVersion::V1)
    } else {
        None
    };
    Some(ArEntry {
        sum,
        version,
        confidence: number(inside).filter(|_| is_shared),
    })
}

/// `AccurateRip v1 signature : 91658A66`.
fn signature(line: &str, last: Option<u32>) -> Option<ArEntry> {
    let line = line.trim_start();
    let version = if line.starts_with("AccurateRip v1 signature") {
        ArVersion::V1
    } else if line.starts_with("AccurateRip v2 signature") {
        ArVersion::V2
    } else {
        return None;
    };
    Some(ArEntry {
        sum: last?,
        version: Some(version),
        confidence: None,
    })
}

impl Paper {
    /// Adds what the end of a log says of a track, unless it said it before.
    fn summary(&mut self, number: u32, entry: ArEntry) {
        let mut tracks = self.tracks.iter_mut().rev();
        match tracks.find(|track| track.number == number) {
            Some(track) if track.accuraterip.iter().any(|e| e.sum == entry.sum) => {}
            Some(track) if track.accuraterip.is_empty() => track.accuraterip.push(entry),
            _ => self.tracks.push(PaperTrack {
                number,
                accuraterip: vec![entry],
                ..PaperTrack::default()
            }),
        }
    }
}

fn accurip(text: &str) -> Paper {
    /// The table that the lines belong to.
    enum Table {
        None,
        Ctdb,
        AccurateRip,
        Crc,
    }
    let mut paper = Paper::default();
    let mut table = Table::None;
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some(first) = words.first() else {
            continue;
        };
        if *first == "Track" {
            table = if line.contains("CTDB") {
                Table::Ctdb
            } else if line.contains("CRC32") {
                Table::Crc
            } else {
                Table::AccurateRip
            };
            continue;
        }
        let number_of = track_number(first);
        if number_of.is_none() && *first != "--" {
            // Such as "Offsetted by 646:", for the sums of other pressings.
            table = Table::None;
            continue;
        }
        // The counts of those who had the same, as in `(17+21/50) Accurately
        // ripped`. Before other words they count something else.
        let shared = |line: &str| -> Option<u32> {
            let (counts, words) = line.split_once('(')?.1.split_once(')')?;
            let counts = counts.split('/').next()?.split('+').filter_map(number);
            let shared = counts.fold(0, u32::saturating_add);
            (shared > 0 && words.trim_start().starts_with("Accurately ripped")).then_some(shared)
        };
        match (&table, number_of) {
            (Table::Ctdb, Some(track)) => {
                paper.track(track).ctdb = shared(line);
            }
            (Table::AccurateRip, Some(track)) => {
                let confidence = shared(line);
                let sums = bracketed(line).next().unwrap_or_default().split('|');
                let versions = [ArVersion::V1, ArVersion::V2];
                for (sum, version) in sums.map(|text| sum(text.trim())).zip(versions) {
                    let entry = sum.map(|sum| ArEntry {
                        sum,
                        version: Some(version),
                        confidence,
                    });
                    paper.track(track).accuraterip.extend(entry);
                }
            }
            (Table::Crc, track) => {
                let mut sums = bracketed(line).map(sum);
                let crc = sums.next().flatten();
                let without_nulls = sums.next().flatten();
                match track {
                    Some(track) => {
                        let track = paper.track(track);
                        (track.crc, track.crc_without_nulls) = (crc, without_nulls);
                    }
                    None => {
                        (paper.disc_crc, paper.disc_crc_without_nulls) = (crc, without_nulls);
                    }
                }
            }
            _ => {}
        }
    }
    paper
}

fn files(text: &str) -> Paper {
    let mut files = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        let first = line.split_once(' ').and_then(|(hash, name)| {
            let name = name.trim_start().trim_start_matches('*');
            Some((name, FileHash::Md5(md5(hash)?)))
        });
        let last = || {
            let (name, hash) = line.rsplit_once([':', ' ', '\t', '*'])?;
            let is_colon = line.get(name.len()..)?.starts_with(':');
            let hash = match md5(hash) {
                // `name:sum` is how the sums of the audio are written.
                Some(hash) if is_colon => FileHash::AudioMd5(hash),
                Some(hash) => FileHash::Md5(hash),
                None => FileHash::Crc32(sum(hash)?),
            };
            Some((name.trim_end(), hash))
        };
        if let Some((name, hash)) = first.or_else(last)
            && !name.is_empty()
        {
            files.push(FileSum {
                name: name.to_owned(),
                hash,
            });
        }
    }
    Paper {
        files,
        ..Paper::default()
    }
}
