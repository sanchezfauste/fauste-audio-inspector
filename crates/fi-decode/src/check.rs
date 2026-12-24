//! Whole-file integrity checks.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_model::{Integrity, StreamInfo, assess};

use crate::{Decoder, OpenError, Outcome};

/// What reading a whole file showed.
#[derive(Debug, Clone, PartialEq)]
pub struct FileCheck {
    pub info: StreamInfo,
    pub outcome: Outcome,
    pub integrity: Integrity,
}

/// Decodes a whole file and assesses its integrity. `None` when `cancel` was
/// set; it is read between blocks.
pub fn check_file(path: &Path, cancel: &AtomicBool) -> Result<Option<FileCheck>, OpenError> {
    let mut decoder = Decoder::open(path)?;
    let info = decoder.info().clone();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        if decoder.next_block().is_none() {
            break;
        }
    }
    let outcome = decoder.finish();
    Ok(Some(FileCheck {
        info,
        integrity: assess(&outcome.checksum, &outcome.faults),
        outcome,
    }))
}
