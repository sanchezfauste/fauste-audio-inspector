//! What the detectors found (spec §5). Every kind of evidence says in how
//! many parts of the track it was found, and where.

use crate::FrameRange;

/// Parts that show something, out of the parts where it could be measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Share {
    pub parts: u32,
    pub of: u32,
}

/// D1: the sound stops abruptly at one frequency.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cutoff {
    pub hz: u32,
    /// How far the level falls there.
    pub drop_db: f32,
    pub share: Share,
    pub ranges: Vec<FrameRange>,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CodecFamily {
    Mp3,
    Aac,
    Vorbis,
}

/// D2: the transform of a lossy codec shows its quantisation at one
/// alignment.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Framing {
    pub family: CodecFamily,
    /// How far that alignment stands out from all others, in robust standard
    /// deviations: the median of the parts that show it.
    pub score: f32,
    pub share: Share,
    pub ranges: Vec<FrameRange>,
}

/// D3: high bands that switch off and on in steps the size of a block.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BandHoles {
    pub from_hz: u32,
    pub share: Share,
    pub ranges: Vec<FrameRange>,
}

/// D4: the sound stops at the highest frequency of a lower sample rate.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RateWall {
    pub source_rate: u32,
    /// Above it there is nothing but noise floor, in every part that shows
    /// the wall.
    pub empty_above: bool,
    pub share: Share,
    pub ranges: Vec<FrameRange>,
}

/// D5: how many bits of each sample are ever used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EffectiveBits {
    pub used: u8,
    pub stated: u8,
}

/// Everything that bears on a lossy origin.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct LossyEvidence {
    pub cutoff: Option<Cutoff>,
    pub framing: Option<Framing>,
    pub holes: Option<BandHoles>,
}
