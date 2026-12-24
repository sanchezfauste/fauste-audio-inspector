//! The checksums that rip logs use, and the rules that compare them with
//! the audio (phase 2 design, §3.2).

/// The AccurateRip sums of a track, in both versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArSum {
    pub v1: u32,
    pub v2: u32,
}

/// Every sum of a track of CD audio. The AccurateRip ones depend on the place
/// of the track in its disc, which its file does not say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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
            confidence: None,
        }
    }
}

/// Whether the audio of a track is what a paper says. `None` if the paper has
/// no sum for it.
fn is_same(sums: &TrackSums, paper: &PaperTrack) -> Option<bool> {
    // The place of a track in its disc is not certain, and a match by chance
    // is one in thousands of millions, so every place is tried.
    let places = [sums.middle, sums.first, sums.last, sums.only];
    let accuraterip = paper.accuraterip.iter().map(|entry| {
        places.iter().any(|sum| {
            let (v1, v2) = (sum.v1 == entry.sum, sum.v2 == entry.sum);
            match entry.version {
                Some(ArVersion::V1) => v1,
                Some(ArVersion::V2) => v2,
                None => v1 || v2,
            }
        })
    });
    let crc = paper
        .crc
        .map(|crc| crc == sums.crc || crc == sums.crc_without_nulls);
    let without_nulls = paper.crc_without_nulls;
    let without_nulls = without_nulls.map(|crc| crc == sums.crc_without_nulls);
    let mut answers = accuraterip.chain(crc).chain(without_nulls).peekable();
    answers.peek()?;
    Some(answers.any(|is_same| is_same))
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
    for track in paper {
        let same = |at: &usize| sums(*at).and_then(|sums| is_same(sums, track)) == Some(true);
        let pair = free.iter().position(same).map(|n| free.remove(n));
        if pair.is_some() {
            let recorded = track
                .accuraterip
                .iter()
                .filter_map(|entry| entry.confidence);
            confidence.push(recorded.chain(track.ctdb).max());
        }
        pairs.push(pair);
    }
    let mut result = Comparison::nothing();
    result.matched = pairs.iter().copied().flatten().collect();
    result.matched.sort_unstable();
    free.retain(|at| !known.contains(at));
    let can_compare = (0..album.len()).any(|at| sums(at).is_some())
        && paper.iter().any(PaperTrack::has_audio_sums);
    let (comparable, silent): (Vec<_>, Vec<_>) =
        free.into_iter().partition(|at| sums(*at).is_some());
    result.not_compared = silent;
    if !can_compare {
        return result;
    }
    if result.matched.is_empty() {
        result.verdict = RipVerdict::OtherAudio;
        result.differing = comparable;
        return result;
    }
    let unmatched = paper.iter().enumerate().zip(&pairs);
    let unmatched = unmatched.filter(|((_, track), pair)| pair.is_none() && track.has_audio_sums());
    for ((n, track), _) in unmatched {
        match place(n, &pairs, album.len()) {
            Some(at) if comparable.contains(&at) => result.differing.push(at),
            Some(at) if result.not_compared.contains(&at) => {}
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

/// Where the track `n` of a paper should be in the album, if the tracks that
/// match on both sides, or the ends, agree on it. Without that, it could be
/// missing and another one be in its place.
fn place(n: usize, pairs: &[Option<usize>], tracks: usize) -> Option<usize> {
    let (before, after) = (pairs.get(..n)?, pairs.get(n + 1..)?);
    let from_before = match before
        .iter()
        .rev()
        .enumerate()
        .find_map(|(d, at)| Some((d, (*at)?)))
    {
        Some((distance, at)) => at + distance + 1,
        None => n,
    };
    let from_after = match after
        .iter()
        .enumerate()
        .find_map(|(d, at)| Some((d, (*at)?)))
    {
        Some((distance, at)) => at.checked_sub(distance + 1)?,
        None => tracks.checked_sub(after.len() + 1)?,
    };
    (from_before == from_after).then_some(from_before)
}

impl PaperTrack {
    fn has_audio_sums(&self) -> bool {
        self.crc.is_some() || self.crc_without_nulls.is_some() || !self.accuraterip.is_empty()
    }
}
