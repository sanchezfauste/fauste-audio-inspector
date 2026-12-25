use std::path::Path;

use fi_app::paths::data_dir_from;
use fi_app::settings::{Problem, Settings};
use tempfile::tempdir;

fn load(text: &str) -> (Settings, Option<Problem>) {
    let dir = tempdir().unwrap();
    let file = dir.path().join("settings.toml");
    std::fs::write(&file, text).unwrap();
    Settings::load(&file)
}

#[test]
fn what_is_saved_comes_back() {
    let dir = tempdir().unwrap();
    // The folder is made when it is needed.
    let file = dir.path().join("new/settings.toml");
    let settings = Settings {
        language: Some("es-ES".to_owned()),
        threads: Some(3),
        range_db: (-100.0, -10.0),
        keep_list: false,
    };
    settings.save(&file).unwrap();
    settings.save(&file).unwrap();
    let (kept, problem) = Settings::load(&file);
    assert_eq!(kept, settings);
    assert!(problem.is_none());
    let files = std::fs::read_dir(file.parent().unwrap()).unwrap();
    assert_eq!(files.count(), 1, "nothing is left behind");
}

#[test]
fn no_file_is_the_defaults_without_a_problem() {
    let (settings, problem) = Settings::load(Path::new("/nowhere/settings.toml"));
    assert_eq!(settings, Settings::default());
    assert!(problem.is_none());
}

#[test]
fn a_wrong_value_is_its_default_and_the_rest_is_kept() {
    let default = Settings::default();
    let (settings, problem) = load("language = \"es-ES\"\nthreads = \"many\"\nfuture = 1\n");
    assert_eq!(settings.language.as_deref(), Some("es-ES"));
    assert_eq!(settings.threads, None);
    assert!(problem.is_none());
    for range in [
        "[1]",
        "[0, -120]",
        "[-50, -49]",
        "[\"a\", 0]",
        "[nan, 0]",
        "[-1e9, 0]",
    ] {
        let (settings, _) = load(&format!("range_db = {range}\nthreads = 2\n"));
        assert_eq!(settings.range_db, default.range_db, "{range}");
        assert_eq!(settings.threads, Some(2));
    }
    for threads in ["0", "-1", "100000"] {
        assert_eq!(load(&format!("threads = {threads}")).0.threads, None);
    }
}

#[test]
fn a_damaged_file_opens_with_defaults() {
    let (settings, problem) = load("language = = \u{0}");
    assert_eq!(settings, Settings::default());
    assert!(problem.is_some());
}

#[test]
fn the_home_variable_moves_everything() {
    let moved = data_dir_from(Some("/moved".into())).unwrap();
    assert_eq!(moved, Path::new("/moved"));
    let usual = data_dir_from(None).unwrap();
    let name = usual.to_string_lossy().to_lowercase();
    assert!(name.contains("fauste"), "{name}");
    // An empty variable is as good as none.
    assert_eq!(data_dir_from(Some("".into())).unwrap(), usual);
}
