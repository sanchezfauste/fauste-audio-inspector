//! Analyses audio files and prints what was found, for development.
//!
//! `cargo run --release -p fi-analysis --example report -- <files>`

use std::path::Path;
use std::sync::atomic::AtomicBool;

use fi_analysis::analyze;

fn main() {
    let never = AtomicBool::new(false);
    for file in std::env::args_os().skip(1) {
        let name = Path::new(&file).display();
        let report = match analyze(Path::new(&file), &never) {
            Ok(Some(report)) => report,
            Ok(None) => continue,
            Err(error) => {
                println!("{name}\tnot analysed: {error}");
                continue;
            }
        };
        println!(
            "{name}\t{:?}\t{:?}\tlossy origin: {:?}\tupsampled: {:?}",
            report.headline, report.integrity, report.lossy_origin, report.upsampled
        );
        if let Some(framing) = &report.lossy.framing {
            let share = framing.share;
            println!(
                "\t{:?} framing, score {:.1}, {} of {} parts",
                framing.family, framing.score, share.parts, share.of
            );
        }
        if let Some(cutoff) = &report.lossy.cutoff {
            let share = cutoff.share;
            println!(
                "\tcutoff at {} Hz, {:.0} dB, {} of {} parts",
                cutoff.hz, cutoff.drop_db, share.parts, share.of
            );
        }
        if let Some(holes) = &report.lossy.holes {
            let share = holes.share;
            println!(
                "\tholes from {} Hz, {} of {} parts",
                holes.from_hz, share.parts, share.of
            );
        }
        if let Some(wall) = &report.wall {
            let share = wall.share;
            println!(
                "\twall of {} Hz, empty above: {}, {} of {} parts",
                wall.source_rate, wall.empty_above, share.parts, share.of
            );
        }
        if let Some(bits) = report.bits.filter(|b| b.used < b.stated) {
            println!("\t{} of {} bits used", bits.used, bits.stated);
        }
    }
}
