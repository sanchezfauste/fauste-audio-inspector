//! The verdict rules (spec §4.2). Pure functions, so that every rule has its
//! own test.

use crate::{Codec, EffectiveBits, Framing, Integrity, LossyEvidence, RateWall};

/// The answer to one question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Level {
    /// Nothing found by the checks that ran. Not a certificate.
    NoIndications,
    /// Something unusual, with plausible innocent explanations.
    Suspicious,
    /// Independent evidence agrees.
    AlmostCertain,
    NotAssessed(Reason),
}

/// Why a question was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Reason {
    /// The file is lossy by definition (V7).
    LossyFormat,
    TooShort,
    TooQuiet,
    /// There is sound, but not in the high frequencies that are examined.
    NoHighSound,
    /// The sound repeats so exactly that chance would look like evidence.
    Repeating,
    /// Too little undamaged audio in a row.
    TooDamaged,
    /// The checks do not cover this sample rate.
    RateNotCovered,
    /// No standard rate below the file's could have been raised to it.
    RateTooLow,
}

/// The detectors that passed calibration (V9). The others can raise
/// suspicion, never near certainty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trust {
    pub cutoff: bool,
    pub framing: bool,
    pub holes: bool,
    pub upsampling: bool,
}

/// The fewest parts that make codec framing consistent.
const CONSISTENT_PARTS: u32 = 4;

/// Whether the audio went through a lossy codec: rules V1, V2, V3 and V9.
pub fn lossy_origin(evidence: &LossyEvidence, trust: &Trust) -> Level {
    let LossyEvidence {
        cutoff,
        framing,
        holes,
    } = evidence;
    let framed = trust.framing && framing.as_ref().is_some_and(is_consistent);
    let other = (trust.cutoff && cutoff.is_some()) || (trust.holes && holes.is_some());
    if framed && other {
        Level::AlmostCertain
    } else if cutoff.is_some() || framing.is_some() || holes.is_some() {
        Level::Suspicious
    } else {
        Level::NoIndications
    }
}

fn is_consistent(framing: &Framing) -> bool {
    let share = framing.share;
    share.parts >= CONSISTENT_PARTS && 2 * share.parts >= share.of
}

/// Whether the sample rate was raised after the fact: rules V4 and V9.
///
/// Record labels have made DSD from their digital masters, and its noise
/// covers what is above the wall: there it is never more than suspicious.
pub fn upsampled(wall: Option<&RateWall>, trust: &Trust, codec: &Codec) -> Level {
    let is_dsd = matches!(codec, Codec::Dsd { .. });
    match wall {
        None => Level::NoIndications,
        Some(_) if is_dsd => Level::Suspicious,
        Some(wall) if trust.upsampling && wall.empty_above && wall.share.parts == wall.share.of => {
            Level::AlmostCertain
        }
        Some(_) => Level::Suspicious,
    }
}

/// The one result shown for a track, from the least to the most serious.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Headline {
    NoIndications,
    NotAssessed,
    Suspicious,
    AlmostCertain,
    Damaged,
}

/// The most serious result of a track (V11).
pub fn headline(
    integrity: Integrity,
    lossy_origin: Level,
    upsampled: Level,
    bits: Option<EffectiveBits>,
) -> Headline {
    let damage = match integrity {
        Integrity::Damaged => Headline::Damaged,
        Integrity::Intact | Integrity::CannotBeVerified => Headline::NoIndications,
    };
    let padding = match bits {
        Some(bits) if bits.used < bits.stated => Headline::Suspicious,
        _ => Headline::NoIndications,
    };
    let of = |level| match level {
        // The question does not apply, so nothing was left unanswered.
        Level::NoIndications | Level::NotAssessed(Reason::RateTooLow) => Headline::NoIndications,
        Level::NotAssessed(_) => Headline::NotAssessed,
        Level::Suspicious => Headline::Suspicious,
        Level::AlmostCertain => Headline::AlmostCertain,
    };
    damage.max(padding).max(of(lossy_origin)).max(of(upsampled))
}
