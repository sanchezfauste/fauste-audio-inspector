//! A stretch of a track.

use fi_model::FrameRange;

/// Some consecutive audio, with full scale at 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// The position of the first frame in the track.
    pub start: u64,
    pub channels: Vec<Vec<f32>>,
}

impl Part {
    /// The frames in a part.
    pub const FRAMES: usize = 32_768;

    pub fn range(&self) -> FrameRange {
        let frames = self.channels.first().map_or(0, Vec::len);
        FrameRange {
            start: self.start,
            end: self.start + frames as u64,
        }
    }
}

/// The median, which reorders the values. 0 for none.
pub(crate) fn median(values: &mut [f32]) -> f32 {
    let middle = values.len() / 2;
    if values.is_empty() {
        return 0.0;
    }
    *values.select_nth_unstable_by(middle, f32::total_cmp).1
}
