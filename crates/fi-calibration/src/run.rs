//! Analysing the variants, and the results file.

use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, Write};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use fi_analysis::{PartFindings, PartWall, Report, THRESHOLDS_VERSION, analyze};
use fi_model::{Level, Share, Trust, headline, lossy_origin, upsampled};
use rayon::prelude::*;

use crate::{Set, Track, Variant};

/// What one analysis gave, as text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Measured {
    pub headline: String,
    pub lossy_origin: String,
    pub upsampled: String,
    pub bits: String,
    pub framing: String,
    pub cutoff: String,
    pub holes: String,
    pub wall: String,
    /// The figures of each part, to choose thresholds from.
    pub parts: String,
}

const COLUMNS: [&str; 16] = [
    "set",
    "class",
    "album",
    "track",
    "variant",
    "thresholds",
    "status",
    "headline",
    "lossy_origin",
    "upsampled",
    "bits",
    "framing",
    "cutoff",
    "holes",
    "wall",
    "parts",
];

/// Results are counted as if every detector could be trusted: that is the
/// question calibration answers.
const FULL_TRUST: Trust = Trust {
    cutoff: true,
    framing: true,
    holes: true,
    upsampling: true,
};

/// Analyses one variant of a track.
pub fn measure(track: &Track, variant: &Variant) -> Result<Measured, String> {
    let analysed = |path: &Path| {
        let report = analyze(path, &AtomicBool::new(false)).map_err(|e| e.to_string())?;
        report.ok_or_else(|| "the analysis was cancelled".to_owned())
    };
    if *variant == Variant::Original {
        return Ok(measured(&analysed(&track.path)?));
    }
    let seconds = seconds(&track.path)?;
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    variant.make(&track.path, seconds, folder.path())?;
    Ok(measured(&analysed(&folder.path().join("variant.wav"))?))
}

fn seconds(path: &Path) -> Result<f64, String> {
    let decoder = fi_decode::Decoder::open(path).map_err(|e| e.to_string())?;
    let info = decoder.info();
    let frames = info.declared_frames.unwrap_or(0) as f64;
    Ok(frames / f64::from(info.sample_rate))
}

fn measured(report: &Report) -> Measured {
    let lossy = match report.lossy_origin {
        Level::NotAssessed(_) => report.lossy_origin,
        _ => lossy_origin(&report.lossy, &FULL_TRUST),
    };
    let raised = match report.upsampled {
        Level::NotAssessed(_) => report.upsampled,
        _ => upsampled(report.wall.as_ref(), &FULL_TRUST, &report.info.codec),
    };
    let share = |share: Share| format!("{}/{}", share.parts, share.of);
    let evidence = &report.lossy;
    Measured {
        headline: format!(
            "{:?}",
            headline(report.integrity, lossy, raised, report.bits)
        ),
        lossy_origin: format!("{lossy:?}"),
        upsampled: format!("{raised:?}"),
        bits: report
            .bits
            .map(|b| format!("{}/{}", b.used, b.stated))
            .unwrap_or_default(),
        framing: evidence.framing.as_ref().map_or_else(String::new, |f| {
            format!("{:?} {:.1} {}", f.family, f.score, share(f.share))
        }),
        cutoff: evidence.cutoff.as_ref().map_or_else(String::new, |c| {
            format!("{} {:.0} {}", c.hz, c.drop_db, share(c.share))
        }),
        holes: evidence
            .holes
            .as_ref()
            .map_or_else(String::new, |h| format!("{} {}", h.from_hz, share(h.share))),
        wall: report.wall.as_ref().map_or_else(String::new, |w| {
            format!("{} {} {}", w.source_rate, w.empty_above, share(w.share))
        }),
        parts: report.parts.iter().map(part).collect::<Vec<_>>().join(";"),
    }
}

/// Framing, cutoff, holes and wall of a part, separated by commas.
fn part(part: &PartFindings) -> String {
    let framing = part.framing.map_or_else(
        |_| String::new(),
        |f| format!("{:?}:{:.2}:{}", f.family, f.score, f.alignment),
    );
    let cutoff = part.cutoff.map_or_else(
        |_| String::new(),
        |c| format!("{:.0}:{:.1}", c.hz, c.drop_db),
    );
    let holes = part
        .holes
        .map_or_else(String::new, |h| format!("{:.0}:{:.2}", h.from_hz, h.rate));
    let wall = match part.wall {
        Err(_) => String::new(),
        Ok(PartWall::None) => "-".to_owned(),
        Ok(PartWall::At {
            source_rate,
            above_db,
        }) => format!("{source_rate}:{above_db:.1}"),
    };
    format!("{framing},{cutoff},{holes},{wall}")
}

/// Runs `measure` on every variant of the tracks of one set, and appends the
/// results to a file. What the file already has is not measured again.
pub fn run(
    tracks: &[Track],
    set: Set,
    results: &Path,
    measure: impl Fn(&Track, &Variant) -> Result<Measured, String> + Sync,
) -> std::io::Result<()> {
    let (file, done) = open(results)?;
    let file = Mutex::new(file);
    let variants = Variant::all();
    let jobs: Vec<(&Track, &Variant)> = tracks
        .iter()
        .filter(|track| track.set() == set)
        .flat_map(|track| variants.iter().map(move |variant| (track, variant)))
        .collect();
    jobs.par_iter().try_for_each(|(track, variant)| {
        let key = [
            set.name().to_owned(),
            track.class.name().to_owned(),
            track.album.to_string(),
            track.number.to_string(),
            variant.name(),
            THRESHOLDS_VERSION.to_string(),
        ]
        .join("\t");
        if done.contains(&key) {
            return Ok(());
        }
        let line = match measure(track, variant) {
            Ok(m) => [
                "ok".to_owned(),
                m.headline,
                m.lossy_origin,
                m.upsampled,
                m.bits,
                m.framing,
                m.cutoff,
                m.holes,
                m.wall,
                m.parts,
            ]
            .join("\t"),
            Err(error) => {
                // An error may name the file: it goes to the screen only.
                eprintln!("album {} track {}: {error}", track.album, track.number);
                format!("error{}", "\t".repeat(9))
            }
        };
        let mut file = file
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        writeln!(file, "{key}\t{line}")
    })
}

/// Opens a results file for appending, and lists what it has. A last line
/// that was cut is removed; Windows only allows that in a file opened for
/// writing, not for appending.
fn open(path: &Path) -> std::io::Result<(File, HashSet<String>)> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    let whole = text.rfind('\n').map_or(0, |end| end + 1);
    file.set_len(whole as u64)?;
    file.seek(std::io::SeekFrom::End(0))?;
    if whole == 0 {
        writeln!(file, "{}", COLUMNS.join("\t"))?;
    }
    let done = text
        .get(..whole)
        .unwrap_or_default()
        .lines()
        .map(|line| line.split('\t').take(6).collect::<Vec<_>>().join("\t"))
        .collect();
    Ok((file, done))
}
