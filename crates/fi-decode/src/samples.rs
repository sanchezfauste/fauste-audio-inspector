//! Decoded buffers as exact samples.

use symphonia::core::audio::GenericAudioBufferRef;

/// One block of audio, one vector per channel, in file order.
#[derive(Debug, Clone, PartialEq)]
pub enum Samples {
    /// Left-justified: full scale is the full `i32` range at every bit
    /// depth, so nothing is lost and depths compare directly.
    Int(Vec<Vec<i32>>),
    Float(Vec<Vec<f32>>),
}

impl Samples {
    pub fn channels(&self) -> usize {
        match self {
            Self::Int(channels) => channels.len(),
            Self::Float(channels) => channels.len(),
        }
    }

    /// Replaces the contents with a decoded buffer, keeping the allocations
    /// while the sample type stays the same.
    pub(crate) fn fill(&mut self, buf: &GenericAudioBufferRef<'_>) {
        use GenericAudioBufferRef::{F32, F64};
        match (matches!(buf, F32(_) | F64(_)), &mut *self) {
            (true, Self::Float(out)) => buf.copy_to_vecs_planar(out),
            (false, Self::Int(out)) => buf.copy_to_vecs_planar(out),
            (true, Self::Int(_)) => {
                let mut out = Vec::new();
                buf.copy_to_vecs_planar(&mut out);
                *self = Self::Float(out);
            }
            (false, Self::Float(_)) => {
                let mut out = Vec::new();
                buf.copy_to_vecs_planar(&mut out);
                *self = Self::Int(out);
            }
        }
    }
}

/// Counts the samples that are not numbers, and keeps where the first one is.
pub(crate) fn note_non_finite(seen: &mut Option<(u64, u64)>, start: u64, channels: &[Vec<f32>]) {
    let invalid = |v: &f32| !v.is_finite();
    let first = channels
        .iter()
        .filter_map(|c| c.iter().position(invalid))
        .min();
    if let Some(first) = first {
        let count: usize = channels
            .iter()
            .map(|c| c.iter().filter(|v| invalid(v)).count())
            .sum();
        let (_, total) = seen.get_or_insert((start + first as u64, 0));
        *total += count as u64;
    }
}
