//! Damage in the audio itself, found by listening for it: the file can be
//! whole and still hold it (phase 2 design, §4). None of it changes the
//! result of a track.

use crate::FrameRange;

/// Places of one kind.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Marks {
    /// The first of them.
    pub ranges: Vec<FrameRange>,
    pub total: u32,
}

/// What was found along a track.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Damage {
    /// D6: the sound falls to digital silence and comes back.
    pub dropouts: Marks,
    /// D7: the wave stays at one value.
    pub stuck: Marks,
    /// D8: a single sample far from those around it.
    pub clicks: Marks,
    /// D9: there is sound in the very first and last moments.
    pub starts_with_sound: bool,
    pub ends_with_sound: bool,
}

/// What marks of one kind mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finding<'a> {
    None,
    /// Worth a listen.
    Places(&'a Marks),
    /// So many that they are part of the recording.
    Habit(u32),
}

impl Damage {
    const USUAL_DROPOUTS: u32 = 8;
    const USUAL_STUCK: u32 = 8;
    const USUAL_CLICKS: u32 = 12;

    pub fn dropouts(&self) -> Finding<'_> {
        finding(&self.dropouts, Self::USUAL_DROPOUTS)
    }

    pub fn stuck(&self) -> Finding<'_> {
        finding(&self.stuck, Self::USUAL_STUCK)
    }

    pub fn clicks(&self) -> Finding<'_> {
        finding(&self.clicks, Self::USUAL_CLICKS)
    }
}

fn finding(marks: &Marks, usual: u32) -> Finding<'_> {
    match marks.total {
        0 => Finding::None,
        total if total > usual => Finding::Habit(total),
        _ => Finding::Places(marks),
    }
}

/// D9 in an album: whether a track is cut at its end. If the next one starts
/// with sound, they were made to be played together.
pub fn is_cut_at_end(track: &Damage, next: Option<&Damage>) -> bool {
    track.ends_with_sound && !next.is_some_and(|next| next.starts_with_sound)
}
