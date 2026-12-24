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

/// How the sums of a paper compare with the audio of an album.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Comparison {
    /// How many tracks of the paper are in the album, exactly.
    pub matched: usize,
    /// Tracks of the album, by position, whose audio is not what the paper
    /// says.
    pub differing: Vec<usize>,
    /// Tracks of the paper, by number, that the album does not have.
    pub missing: Vec<u32>,
    /// Tracks of the album that the paper does not speak of.
    pub extra: Vec<usize>,
    /// Tracks of the album that cannot be compared: they were not read whole,
    /// or are not CD audio.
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
    pub fn verdict(&self) -> RipVerdict {
        match (self.matched, self.differing.len()) {
            (0, 0) => RipVerdict::NothingToCompare,
            (0, _) => RipVerdict::OtherAudio,
            (_, 0) => RipVerdict::Matches,
            _ => RipVerdict::Differs,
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
/// `None` stands for a track without sums.
pub fn compare_tracks(album: &[Option<TrackSums>], paper: &[PaperTrack]) -> Comparison {
    let mut free: Vec<usize> = (0..album.len()).collect();
    let sums = |at: usize| album.get(at).and_then(Option::as_ref);
    let mut result = Comparison::default();
    let mut unmatched = Vec::new();
    let mut confidence = Vec::new();
    for track in paper {
        let same = |at: &usize| sums(*at).and_then(|sums| is_same(sums, track)) == Some(true);
        if let Some(at) = free.iter().position(same) {
            free.remove(at);
            result.matched += 1;
            let recorded = track
                .accuraterip
                .iter()
                .filter_map(|entry| entry.confidence);
            confidence.push(recorded.chain(track.ctdb).max());
        } else if track.has_audio_sums() {
            unmatched.push(track.number);
        }
    }
    let (mut comparable, silent): (Vec<_>, Vec<_>) =
        free.into_iter().partition(|at| sums(*at).is_some());
    // Those left on both sides differ, one for one.
    let differing = comparable.len().min(unmatched.len());
    result.extra = comparable.split_off(differing);
    result.differing = comparable;
    // Then a track that could not be read is one of those not found.
    result.missing = unmatched.split_off((differing + silent.len()).min(unmatched.len()));
    result.not_compared = silent;
    if result.matched + result.differing.len() == 0 {
        // Nothing was compared, so nothing is missing either.
        (result.missing, result.extra) = (Vec::new(), Vec::new());
    }
    result.confidence = confidence
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .and_then(|all| all.into_iter().min());
    result
}

impl PaperTrack {
    fn has_audio_sums(&self) -> bool {
        self.crc.is_some() || self.crc_without_nulls.is_some() || !self.accuraterip.is_empty()
    }
}
