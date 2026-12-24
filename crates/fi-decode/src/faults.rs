//! The faults of one file, bounded in memory.

use fi_model::DecodeFault;

/// Faults kept per file. A badly damaged file can have one per packet; the
/// rest are counted.
pub const MAX_FAULTS: usize = 1000;

#[derive(Debug, Default)]
pub(crate) struct FaultLog {
    kept: Vec<DecodeFault>,
    omitted: u64,
}

impl FaultLog {
    pub fn push(&mut self, fault: DecodeFault) {
        if self.kept.len() < MAX_FAULTS {
            self.kept.push(fault);
        } else {
            self.omitted += 1;
        }
    }

    /// The faults kept, and how many more there were.
    pub fn into_parts(self) -> (Vec<DecodeFault>, u64) {
        (self.kept, self.omitted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faults_are_capped_and_counted() {
        let mut log = FaultLog::default();
        for at in 0..1500 {
            log.push(DecodeFault::CorruptPacket { at });
        }
        let (kept, omitted) = log.into_parts();
        assert_eq!(kept.len(), MAX_FAULTS);
        assert_eq!(kept.first(), Some(&DecodeFault::CorruptPacket { at: 0 }));
        assert_eq!(omitted, 500);
    }
}
