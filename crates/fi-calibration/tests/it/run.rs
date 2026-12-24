use std::path::Path;

use fi_calibration::{Class, Measured, Set, Track, Variant, manifest, run};
use tempfile::tempdir;

fn tracks(text: &str) -> Vec<Track> {
    manifest(text).unwrap()
}

const MANIFEST: &str = "1\tverified\t/music/Secret Name/01.flac\n\
                        1\tverified\t/music/Secret Name/02.flac\n\
                        2\tfree\t/music/Other/01.flac\n";

fn measured() -> Measured {
    Measured {
        headline: "NoIndications".to_owned(),
        ..Measured::default()
    }
}

#[test]
fn every_variant_of_the_spec_is_listed() {
    let names: Vec<String> = Variant::all().iter().map(Variant::name).collect();
    for name in [
        "original",
        "mp3-128",
        "mp3-192",
        "mp3-256",
        "mp3-320",
        "mp3-v0",
        "mp3-v2",
        "aac-128",
        "aac-192",
        "aac-256",
        "opus-96",
        "opus-128",
        "opus-192",
        "vorbis-q5",
        "vorbis-q8",
        "raised-96000",
        "raised-96000-simple",
        "mp3-320-at-48000",
        "filtered-20000",
        "filtered-20500-at-48000",
        "raised-192000",
        "padded-24",
        "mp3-192+trim",
        "mp3-192+gain",
        "mp3-320+trim",
        "mp3-320+gain",
        "aac-256+trim",
        "aac-256+gain",
    ] {
        assert!(names.iter().any(|n| n == name), "{name}");
    }
    let mut unique = names.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), names.len());
}

#[test]
fn albums_never_share_sets() {
    let tracks = tracks(MANIFEST);
    assert_eq!(tracks[0].set(), Set::HeldOut);
    assert_eq!(tracks[1].set(), Set::HeldOut);
    assert_eq!(tracks[2].set(), Set::Tuning);
    assert_eq!((tracks[1].album, tracks[1].number), (1, 2));
    assert_eq!(tracks[2].class, Class::Free);
}

#[test]
fn a_wrong_manifest_line_is_named() {
    let error = manifest("1\tverified\t/a.flac\n2\tgenuine\t/b.flac\n").unwrap_err();
    assert!(error.to_string().contains("line 2"), "{error}");
}

#[test]
fn only_the_named_set_is_run_and_results_hold_no_path() {
    let dir = tempdir().unwrap();
    let results = dir.path().join("results.tsv");
    run(&tracks(MANIFEST), Set::Tuning, &results, |_, _| {
        Ok(measured())
    })
    .unwrap();
    let text = std::fs::read_to_string(&results).unwrap();
    assert_eq!(text.lines().count(), 1 + Variant::all().len());
    assert!(
        text.lines()
            .skip(1)
            .all(|l| l.starts_with("tuning\tfree\t2\t1\t"))
    );
    for private in ["Secret", "Other", "/music", ".flac"] {
        assert!(!text.contains(private), "{private}");
    }
}

#[test]
fn a_failed_encoder_is_an_error_line() {
    let dir = tempdir().unwrap();
    let results = dir.path().join("results.tsv");
    run(
        &tracks(MANIFEST),
        Set::Tuning,
        &results,
        |_, variant| match variant {
            Variant::Original => Ok(measured()),
            _ => Err("could not open /music/Other/01.flac".to_owned()),
        },
    )
    .unwrap();
    let text = std::fs::read_to_string(&results).unwrap();
    let errors = text.lines().filter(|l| l.contains("\terror")).count();
    assert_eq!(errors, Variant::all().len() - 1);
    assert!(!text.contains("/music"));
}

#[test]
fn an_interrupted_run_goes_on() {
    let dir = tempdir().unwrap();
    let results = dir.path().join("results.tsv");
    let tracks = tracks(MANIFEST);
    run(&tracks, Set::Tuning, &results, |_, _| Ok(measured())).unwrap();
    let whole = std::fs::read_to_string(&results).unwrap();
    // The last line was being written.
    let cut = whole.trim_end().rfind('\n').unwrap() + 10;
    std::fs::write(&results, &whole[..cut]).unwrap();
    let calls = std::sync::atomic::AtomicUsize::new(0);
    run(&tracks, Set::Tuning, &results, |_, _| {
        calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(measured())
    })
    .unwrap();
    assert_eq!(calls.into_inner(), 1);
    let again = std::fs::read_to_string(&results).unwrap();
    assert_eq!(again.lines().count(), whole.lines().count());
}

#[test]
fn a_file_that_is_not_there_is_an_error_and_not_a_panic() {
    let track = Track {
        album: 2,
        number: 1,
        class: Class::Verified,
        path: Path::new("/nowhere/a.flac").to_owned(),
    };
    assert!(fi_calibration::measure(&track, &Variant::Original).is_err());
}
