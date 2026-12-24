#![no_main]
//! Any bytes give a result or a named error, never a crash.

use std::io::Write;
use std::sync::atomic::AtomicBool;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(data).unwrap();
    let _ = fi_decode::check_file(file.path(), &AtomicBool::new(false));
});
