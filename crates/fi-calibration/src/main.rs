//! `fi-calibration`: see `docs/technical/calibration.md`.

use std::num::NonZeroU32;
use std::path::Path;
use std::process::ExitCode;

use fi_calibration::{Set, damage, manifest, measure, run, summary};

const USAGE: &str = "usage:
  fi-calibration run <manifest> <results> --set tuning|held-out [--every N] [--jobs N]
  fi-calibration summary <results>
  fi-calibration damage <manifest> tuning|held-out";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["run", manifest, results, options @ ..] => start(manifest, results, options),
        ["summary", results] => std::fs::read_to_string(results)
            .map(|text| print!("{}", summary(&text)))
            .map_err(|e| e.to_string()),
        ["damage", list, "tuning"] => look_for_damage(list, Set::Tuning),
        ["damage", list, "held-out"] => look_for_damage(list, Set::HeldOut),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn look_for_damage(list: &str, set: Set) -> Result<(), String> {
    let text = std::fs::read_to_string(list).map_err(|e| e.to_string())?;
    let tracks = manifest(&text).map_err(|e| e.to_string())?;
    print!("{}", damage(&tracks, set));
    Ok(())
}

fn start(list: &str, results: &str, options: &[&str]) -> Result<(), String> {
    let (mut set, mut every, mut jobs) = (None, 1, 0);
    for option in options.chunks(2) {
        match option {
            ["--set", "tuning"] => set = Some(Set::Tuning),
            ["--set", "held-out"] => set = Some(Set::HeldOut),
            ["--every", n] => every = n.parse::<NonZeroU32>().map_err(|_| USAGE)?.get(),
            ["--jobs", n] => jobs = n.parse().map_err(|_| USAGE)?,
            _ => return Err(USAGE.to_owned()),
        }
    }
    let set = set.ok_or(USAGE)?;
    rayon::ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .map_err(|e| e.to_string())?;
    let text = std::fs::read_to_string(list).map_err(|e| e.to_string())?;
    let mut tracks = manifest(&text).map_err(|e| e.to_string())?;
    // One track in every few, spread over all albums.
    tracks.retain(|track| track.number % every == 1 % every);
    run(&tracks, set, Path::new(results), measure).map_err(|e| e.to_string())
}
