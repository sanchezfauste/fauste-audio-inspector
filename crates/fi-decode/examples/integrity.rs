//! Checks audio files and prints one line for each.
//!
//! `cargo run --release -p fi-decode --example integrity -- <files or folders>`

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use fi_decode::{FileCheck, check_file};
use fi_model::{DecodeFault, SampleFormat};

fn main() {
    let mut files = Vec::new();
    for arg in std::env::args_os().skip(1) {
        collect(Path::new(&arg), &mut files);
    }
    files.sort();
    let never = AtomicBool::new(false);
    for file in files {
        match check_file(&file, &never) {
            Ok(Some(check)) => println!("{}\t{}", file.display(), describe(&check)),
            Ok(None) => {}
            Err(error) => println!("{}\tnot checked: {error}", file.display()),
        }
    }
}

/// Every file under `path`; links to folders are not followed.
fn collect(path: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(path) else {
        files.push(path.to_owned());
        return;
    };
    for entry in entries.flatten() {
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => collect(&entry.path(), files),
            Ok(kind) if kind.is_file() => files.push(entry.path()),
            _ => {}
        }
    }
}

fn describe(check: &FileCheck) -> String {
    let info = &check.info;
    let depth = match info.format {
        Some(SampleFormat::Int { bits }) => format!("{bits}-bit"),
        Some(SampleFormat::Float) => "float".to_owned(),
        None => "lossy".to_owned(),
    };
    let time = |frame: u64| {
        let seconds = frame as f64 / f64::from(info.sample_rate);
        format!("{}:{:06.3}", (seconds / 60.0) as u64, seconds % 60.0)
    };
    let mut line = format!(
        "{:?}\t{} Hz\t{depth}\t{} ch\t{:?}",
        info.codec, info.sample_rate, info.channels, check.integrity
    );
    for fault in &check.outcome.faults {
        line.push('\t');
        line.push_str(&match fault {
            DecodeFault::Gap(gap) => format!("missing {}-{}", time(gap.start), time(gap.end)),
            DecodeFault::CorruptPacket { at } => format!("corrupt at {}", time(*at)),
            DecodeFault::Truncated { expected, decoded } => {
                format!("ends at {} of {}", time(*decoded), time(*expected))
            }
            DecodeFault::Incomplete { expected, decoded } => {
                format!("only {} of {}", time(*decoded), time(*expected))
            }
            DecodeFault::NonFinite { first_at, count } => {
                format!("{count} invalid samples from {}", time(*first_at))
            }
        });
    }
    if check.outcome.faults_omitted > 0 {
        line.push_str(&format!("\tand {} more", check.outcome.faults_omitted));
    }
    line
}
