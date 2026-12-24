//! D5: effective bits.

use fi_model::EffectiveBits;

/// The bits that any sample ever uses, over all channels.
#[derive(Debug, Clone, Copy, Default)]
pub struct BitCounter(i32);

impl BitCounter {
    /// Adds left-justified samples.
    pub fn add(&mut self, channels: &[Vec<i32>]) {
        for sample in channels.iter().flatten() {
            self.0 |= sample;
        }
    }

    /// `None` when every sample is zero: silence says nothing about depth.
    pub fn effective(&self, stated: u8) -> Option<EffectiveBits> {
        let used = (i32::BITS - self.0.trailing_zeros()) as u8;
        (used > 0).then_some(EffectiveBits {
            used: used.min(stated),
            stated,
        })
    }
}
