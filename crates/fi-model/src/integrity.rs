//! Whether a file still holds what was encoded into it (spec §5.1). This
//! says nothing about where the audio came from: a fake can be intact.

use crate::FrameRange;

/// The checksum of the audio stored in the file against the decoded audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Checksum {
    Match,
    Mismatch,
    /// The format has none, the encoder left it out, or the file was not
    /// decoded to its end.
    Absent,
}

/// Something wrong found while decoding. Positions are in frames.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DecodeFault {
    /// Audio missing from the middle of the stream.
    Gap(FrameRange),
    /// A piece of the file that could not be decoded.
    CorruptPacket { at: u64 },
    /// The stream ends before the length the file declares.
    Truncated { expected: u64, decoded: u64 },
    /// Less audio than the file declares, in a format that does not tell
    /// where it is missing.
    Incomplete { expected: u64, decoded: u64 },
    /// Samples that are not numbers (NaN or infinite), over all channels.
    NonFinite { first_at: u64, count: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Integrity {
    /// Identical to what was encoded.
    Intact,
    Damaged,
    /// Nothing wrong was seen, and there is no checksum to prove it.
    CannotBeVerified,
}

/// Any fault means damage, whatever the checksum says.
pub fn assess(checksum: &Checksum, faults: &[DecodeFault]) -> Integrity {
    match checksum {
        _ if !faults.is_empty() => Integrity::Damaged,
        Checksum::Match => Integrity::Intact,
        Checksum::Mismatch => Integrity::Damaged,
        Checksum::Absent => Integrity::CannotBeVerified,
    }
}
