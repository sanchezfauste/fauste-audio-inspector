//! The checksums that rip logs use.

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
