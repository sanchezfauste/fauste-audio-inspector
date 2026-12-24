//! The faults of one file, bounded in memory.

use fi_model::DecodeFault;

/// Faults with a position kept per file. A badly damaged file can have one per packet; the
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

    /// For the few faults that describe the whole file: kept over the limit.
    pub fn push_always(&mut self, fault: DecodeFault) {
        self.kept.push(fault);
    }

    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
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

    #[test]
    fn a_fault_of_the_whole_file_is_never_left_out() {
        let mut log = FaultLog::default();
        for at in 0..1500 {
            log.push(DecodeFault::CorruptPacket { at });
        }
        let end = DecodeFault::Truncated {
            expected: 2,
            decoded: 1,
        };
        log.push_always(end.clone());
        let (kept, omitted) = log.into_parts();
        assert_eq!(kept.last(), Some(&end));
        assert_eq!(omitted, 500);
    }
}
