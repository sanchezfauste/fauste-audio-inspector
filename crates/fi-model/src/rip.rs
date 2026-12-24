//! The checksums that rip logs use, and the rules that compare them with
//! the audio (phase 2 design, §3.2).

/// The AccurateRip sums of a track, in both versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct ArSum {
    pub v1: u32,
    pub v2: u32,
}

/// Every sum of a track of CD audio. The AccurateRip ones depend on the place
/// of the track in its disc, which its file does not say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct TrackSums {
    pub frames: u64,
    /// CRC-32 of the samples as a WAV file holds them.
    pub crc: u32,
    /// The same, without the samples that are zero.
    pub crc_without_nulls: u32,
    pub bytes_without_nulls: u64,
    pub middle: ArSum,
    pub first: ArSum,
    pub last: ArSum,
    /// The only track of a disc.
    pub only: ArSum,
}

/// What a rip log or a checksum file says about one track.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PaperTrack {
    pub number: u32,
    pub crc: Option<u32>,
    pub crc_without_nulls: Option<u32>,
    pub accuraterip: Vec<ArEntry>,
    /// How long it is, from the table of contents.
    pub frames: Option<u64>,
    /// How many others had the same rip in CTDB, as recorded.
    pub ctdb: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArVersion {
    V1,
    V2,
}

/// An AccurateRip sum of the audio, as recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArEntry {
    pub sum: u32,
    /// Older logs do not say it.
    pub version: Option<ArVersion>,
    /// How many others had the same rip. `None` if nobody had.
    pub confidence: Option<u32>,
}

/// How the sums of a paper compare with the audio of an album. Tracks of the
/// album are given by position, and those of the paper by number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub verdict: RipVerdict,
    /// The tracks that are what the paper says.
    pub matched: Vec<usize>,
    /// Tracks whose audio is not what the paper says.
    pub differing: Vec<usize>,
    /// Tracks of the paper that the album does not have.
    pub missing: Vec<u32>,
    /// Tracks that no paper speaks of.
    pub extra: Vec<usize>,
    /// Tracks that cannot be compared: they were not read whole, or are not
    /// CD audio.
    pub not_compared: Vec<usize>,
    /// Tracks known to match only by AccurateRip, which leaves out the first or
    /// last moment of a disc.
    pub ends_unknown: Vec<usize>,
    /// The fewest others who had the same rip, as recorded, when it is so for
    /// every track that matches.
    pub confidence: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RipVerdict {
    /// All that can be compared is what the paper says.
    Matches,
    /// Some tracks are the same, and some are not.
    Differs,
    /// No track is what the paper says: it speaks of other audio.
    OtherAudio,
    /// No track is in the paper, but they are not as many, or not all of them
    /// could be compared. It proves nothing.
    NotFound,
    /// The one sum of a whole disc is not that of the tracks together. Gaps
    /// saved in another way are enough for that.
    DiscDiffers,
    NothingToCompare,
}

impl Comparison {
    /// Without a track that could be compared.
    pub fn nothing() -> Self {
        Self {
            verdict: RipVerdict::NothingToCompare,
            matched: Vec::new(),
            differing: Vec::new(),
            missing: Vec::new(),
            extra: Vec::new(),
            not_compared: Vec::new(),
            ends_unknown: Vec::new(),
            confidence: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Match {
    Whole,
    /// All but what AccurateRip leaves out.
    ButTheEnds,
}

/// Whether the audio of a track is what a paper says.
fn compare(sums: &TrackSums, paper: &PaperTrack) -> Option<Match> {
    let is = |sum: Option<u32>, wanted: u32| sum == Some(wanted) && wanted != 0;
    if is(paper.crc, sums.crc)
        || is(paper.crc, sums.crc_without_nulls)
        || is(paper.crc_without_nulls, sums.crc_without_nulls)
    {
        return Some(Match::Whole);
    }
    // The place of a track in its disc is not certain, and a match by chance
    // is one in thousands of millions, so every place is tried. Silence is
    // zero in all of them, and says nothing.
    let is_any = |places: &[ArSum]| {
        paper.accuraterip.iter().any(|entry| {
            places.iter().any(|sum| {
                let (v1, v2) = (is(Some(entry.sum), sum.v1), is(Some(entry.sum), sum.v2));
                match entry.version {
                    Some(ArVersion::V1) => v1,
                    Some(ArVersion::V2) => v2,
                    None => v1 || v2,
                }
            })
        })
    };
    if is_any(&[sums.middle]) {
        Some(Match::Whole)
    } else if is_any(&[sums.first, sums.last, sums.only]) {
        Some(Match::ButTheEnds)
    } else {
        None
    }
}

/// Compares the tracks of an album, in order, with those of a paper. They are
/// paired by their audio, so a second disc or another order does no harm.
/// `None` stands for a track without sums; `known` are the tracks that other
/// papers of the album match.
pub fn compare_tracks(
    album: &[Option<TrackSums>],
    paper: &[PaperTrack],
    known: &[usize],
) -> Comparison {
    let sums = |at: usize| album.get(at).and_then(Option::as_ref);
    let mut free: Vec<usize> = (0..album.len()).collect();
    // For each track of the paper, that of the album.
    let mut pairs: Vec<Option<usize>> = Vec::new();
    let mut confidence = Vec::new();
    let mut result = Comparison::nothing();
    for track in paper {
        let same = |at: &usize| Some((*at, compare(sums(*at)?, track)?));
        let pair = free.iter().find_map(same);
        if let Some((at, kind)) = pair {
            free.retain(|free| *free != at);
            result.matched.push(at);
            if kind == Match::ButTheEnds {
                result.ends_unknown.push(at);
            }
            let recorded = track.accuraterip.iter();
            let recorded = recorded.filter_map(|entry| entry.confidence);
            confidence.push(recorded.chain(track.ctdb).max());
        }
        pairs.push(pair.map(|(at, _)| at));
    }
    result.matched.sort_unstable();
    result.ends_unknown.sort_unstable();
    // Silence is alike everywhere: it neither differs nor is left over.
    let is_silent = |at: usize| sums(at).is_some_and(|sums| sums.bytes_without_nulls == 0);
    free.retain(|at| !known.contains(at) && !is_silent(*at));
    let (comparable, not_compared): (Vec<_>, Vec<_>) =
        free.into_iter().partition(|at| sums(*at).is_some());
    result.not_compared = not_compared;
    if result.matched.iter().all(|at| is_silent(*at)) {
        result.matched.clear();
        let has_sums = |track: &&PaperTrack| track.has_audio_sums();
        let in_paper = paper.iter().filter(has_sums).count();
        let has_audio = (0..album.len()).any(|at| sums(at).is_some() && !is_silent(at));
        if in_paper == 0 || !has_audio {
            return result;
        }
        // A disc in one file, a bonus track by itself or a log of several
        // discs give no match either.
        let are_the_same = in_paper == album.len() && result.not_compared.is_empty();
        if are_the_same {
            result.verdict = RipVerdict::OtherAudio;
            result.differing = comparable;
        } else {
            result.verdict = RipVerdict::NotFound;
        }
        return result;
    }
    for (n, (track, pair)) in paper.iter().zip(&pairs).enumerate() {
        if pair.is_some() || !track.has_audio_sums() || is_ripped_again(n, paper, &pairs) {
            continue;
        }
        let place = Place::of(n, &pairs, album.len());
        let lasts_the_same = |at| {
            let frames = sums(at).map(|sums| sums.frames);
            track.frames.is_some() && frames == track.frames
        };
        match place {
            Some(Place { at, .. }) if result.not_compared.contains(&at) => {}
            Some(Place { at, is_between })
                if comparable.contains(&at) && (is_between || lasts_the_same(at)) =>
            {
                result.differing.push(at);
            }
            _ => result.missing.push(track.number),
        }
    }
    let is_extra = |at: &usize| !result.differing.contains(at);
    result.extra = comparable.into_iter().filter(is_extra).collect();
    result.verdict = if result.differing.is_empty() {
        RipVerdict::Matches
    } else {
        RipVerdict::Differs
    };
    let confidence: Option<Vec<u32>> = confidence.into_iter().collect();
    result.confidence = confidence.and_then(|all| all.into_iter().min());
    result
}

/// Whether the entry beside this one is of the same track, and matches.
fn is_ripped_again(n: usize, paper: &[PaperTrack], pairs: &[Option<usize>]) -> bool {
    let number = |n: usize| paper.get(n).map(|track| track.number);
    [n.checked_sub(1), Some(n + 1)]
        .into_iter()
        .flatten()
        .any(|other| number(other) == number(n) && matches!(pairs.get(other), Some(Some(_))))
}

/// Where a track of a paper should be in the album.
struct Place {
    at: usize,
    /// Between two tracks that match. At an end, there may be one track less
    /// and a bonus track in its place.
    is_between: bool,
}

impl Place {
    /// `None` when what is before and what is after do not agree.
    fn of(n: usize, pairs: &[Option<usize>], tracks: usize) -> Option<Self> {
        let (before, after) = (pairs.get(..n)?, pairs.get(n + 1..)?);
        let before = before
            .iter()
            .rev()
            .zip(1..)
            .find_map(|(at, d)| Some((*at)? + d));
        let last = tracks.checked_sub(after.len() + 1);
        let after = after.iter().zip(1..).find_map(|(at, d)| Some(((*at)?, d)));
        let from_after = match after {
            Some((at, distance)) => at.checked_sub(distance)?,
            None => last?,
        };
        let at = before.unwrap_or(n);
        (at == from_after).then_some(Self {
            at,
            is_between: before.is_some() && after.is_some(),
        })
    }
}

impl PaperTrack {
    fn has_audio_sums(&self) -> bool {
        let has = |sum: Option<u32>| sum.is_some_and(|sum| sum != 0);
        has(self.crc)
            || has(self.crc_without_nulls)
            || self.accuraterip.iter().any(|entry| entry.sum != 0)
    }
}
