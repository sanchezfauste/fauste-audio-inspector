use std::path::PathBuf;

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fi_app::export::{Export, Found};
use fi_app::settings::Settings;
use fi_app::ui::{Files, InspectorApp, theme};
use fi_text::LOCALES;
use tempfile::{TempDir, tempdir};

use crate::support::{idle, light_wav, wav};

pub type Window = Harness<'static, InspectorApp>;

fn window(language: &'static str) -> Window {
    let settings = Settings {
        language: Some(language.to_owned()),
        ..Settings::default()
    };
    window_with(settings, Files::default())
}

pub fn window_with(settings: Settings, files: Files) -> Window {
    Harness::builder()
        .with_size([900.0, 600.0])
        .with_max_steps(32)
        .build_eframe(move |cc| {
            theme::apply(&cc.egui_ctx);
            InspectorApp::new(&cc.egui_ctx, settings, files).unwrap()
        })
}

fn settings_in(file: PathBuf) -> Files {
    Files {
        settings: Some(file),
        ..Files::default()
    }
}

fn folder(names: &[&str], seconds: f32) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let wav = wav(seconds);
    for name in names {
        std::fs::write(dir.path().join(name), &wav).unwrap();
    }
    let path = dir.path().to_owned();
    (dir, path)
}

/// Adds a folder and waits for its results.
pub fn add(window: &mut Window, path: PathBuf, tracks: usize) {
    window.state_mut().session_mut().add(vec![path]);
    let start = std::time::Instant::now();
    while window.state().session().tracks().len() < tracks || !idle(window.state().session()) {
        window.step();
        assert!(start.elapsed().as_secs() < 240, "it never ended");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    window.run_steps(3);
}

/// Every text in the window, as a screen reader finds it.
fn texts(window: &Window) -> Vec<String> {
    fn walk<'a>(node: egui_kittest::Node<'a>, out: &mut Vec<String>) {
        let n = node.accesskit_node();
        out.extend(n.label());
        out.extend(n.value());
        for child in node.children() {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(window.root(), &mut out);
    out
}

pub fn says(window: &Window, part: &str) -> bool {
    texts(window).iter().any(|text| text.contains(part))
}

#[test]
fn an_empty_window_says_what_to_do() {
    let mut window = window("en-US");
    window.run_steps(2);
    assert!(says(&window, "Drop an album or some files here"));
    window.get_by_role_and_label(Role::Button, "Add files");
    window.get_by_role_and_label(Role::Button, "Add folder");
}

#[test]
fn choosing_a_row_shows_its_result() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.5);
    std::fs::write(path.join("3.flac"), "nothing").unwrap();
    let mut window = window("en-US");
    add(&mut window, path, 3);
    // Every state has words, not only a colour.
    window.get_by_label("1.wav. Not assessed");
    window.get_by_label("3.flac. Not analysed").click();
    window.run_steps(3);
    assert!(
        says(&window, "could not be read")
            || says(&window, "not supported")
            || says(&window, "malformed")
    );
    window.get_by_label("2.wav. Not assessed").click();
    window.run_steps(3);
    assert!(says(&window, "the track is too short."));
    assert!(says(&window, "PCM · 44.1 kHz · 16 bits"));
    assert!(says(&window, "Integrity: Cannot be verified"));
}

#[test]
fn arrow_keys_move_through_the_list() {
    let (_dir, path) = folder(&["1.wav", "2.wav", "3.wav"], 0.1);
    let mut window = window("en-US");
    add(&mut window, path, 3);
    window.get_by_label("1.wav. Not assessed").click();
    window.run_steps(2);
    let chosen = |window: &Window| {
        let id = window.state().selected().unwrap();
        let track = window.state().session().track(id).unwrap();
        track.path.file_name().unwrap().to_owned()
    };
    for (key, expected) in [
        (Key::ArrowDown, "2.wav"),
        (Key::ArrowDown, "3.wav"),
        (Key::ArrowDown, "3.wav"),
        (Key::ArrowUp, "2.wav"),
        (Key::Home, "1.wav"),
        (Key::End, "3.wav"),
    ] {
        window.key_press(key);
        window.run_steps(3);
        assert_eq!(chosen(&window), expected, "{key:?}");
    }
}

#[test]
fn removing_a_row_keeps_the_file() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    let mut window = window("en-US");
    add(&mut window, path.clone(), 2);
    window.get_by_label("1.wav. Not assessed").click();
    window.run_steps(2);
    window.key_press(Key::Delete);
    window.run_steps(3);
    assert_eq!(window.state().session().tracks().len(), 1);
    assert!(path.join("1.wav").exists());
    assert!(window.query_by_label("1.wav. Not assessed").is_none());
    // The next one is chosen, so that several can be removed in a row.
    assert!(window.state().selected().is_some());
}

#[test]
fn progress_and_cancel_are_shown_while_analysing() {
    let (_dir, path) = folder(&["1.wav", "2.wav", "3.wav"], 240.0);
    let mut window = window("en-US");
    window.state_mut().session_mut().add(vec![path]);
    let start = std::time::Instant::now();
    while window.state().session().tracks().is_empty() {
        window.step();
        assert!(start.elapsed().as_secs() < 30);
    }
    window.run_steps(2);
    assert!(says(&window, "of 3"), "{:?}", texts(&window));
    window.get_by_role_and_label(Role::Button, "Cancel").click();
    window.run_steps(3);
    assert!(idle(window.state().session()));
    assert!(window.query_by_label("Cancel").is_none());
    assert!(says(&window, "3.wav. Cancelled"));
}

#[test]
fn a_list_of_10000_draws_only_what_is_seen() {
    let dir = tempdir().unwrap();
    for n in 0..10_000 {
        std::fs::write(dir.path().join(format!("{n}.wav")), "").unwrap();
    }
    let mut window = window("en-US");
    add(&mut window, dir.path().to_owned(), 10_000);
    let rows = texts(&window)
        .iter()
        .filter(|t| t.contains(".wav. "))
        .count();
    assert!((5..60).contains(&rows), "{rows}");
    let start = std::time::Instant::now();
    window.run_steps(10);
    assert!(start.elapsed().as_millis() < 1500, "{:?}", start.elapsed());
}

#[test]
fn terms_are_explained_by_keyboard() {
    let (_dir, path) = folder(&["1.wav"], 0.1);
    let mut window = window("en-US");
    add(&mut window, path, 1);
    window.get_by_label("1.wav. Not assessed").click();
    window.run_steps(3);
    let help = "take less space";
    assert!(!says(&window, help));
    window.get_all_by_label("lossy").next().unwrap().focus();
    window.run_steps(4);
    assert!(says(&window, help), "{:?}", texts(&window));
}

#[test]
fn the_spanish_window_has_no_english() {
    let (_dir, path) = folder(&["1.wav"], 0.1);
    let mut window = window("es-ES");
    window.run_steps(2);
    assert!(says(&window, "Suelta aquí un disco"));
    add(&mut window, path, 1);
    window.get_by_label("1.wav. No evaluado").click();
    window.run_steps(3);
    for text in texts(&window) {
        for english in ["the ", "Add", "file ", "Why", "None", "app-", "heading-"] {
            assert!(!text.contains(english), "{text}");
        }
    }
}

#[test]
fn long_names_do_not_break_the_layout() {
    let name = format!("{}.wav", "A very long name ".repeat(12));
    let (_dir, path) = folder(&[&name], 0.1);
    let mut window = window("en-US");
    add(&mut window, path, 1);
    assert!(window.state().selected().is_some());
    window.run_steps(3);
    let button = window.get_by_role_and_label(Role::Button, "Remove from the list");
    assert!(button.rect().right() <= 900.0, "{:?}", button.rect());
    assert!(button.rect().width() > 10.0);
}

/// A window with half a minute of noise and its spectrogram.
fn with_spectrogram() -> (Window, TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().to_owned();
    std::fs::write(path.join("1.wav"), light_wav(30.0)).unwrap();
    let mut window = window("en-US");
    add(&mut window, path.clone(), 1);
    ready(&mut window);
    (window, dir, path)
}

/// Waits until the spectrogram is as fine as the view asks for.
fn ready(window: &mut Window) {
    let start = std::time::Instant::now();
    window.step();
    while !window.state().picture().is_ready() {
        window.step();
        assert!(start.elapsed().as_secs() < 240, "it never ended");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    window.run_steps(2);
}

#[test]
fn the_readout_gives_time_frequency_and_level() {
    let (mut window, _dir, _path) = with_spectrogram();
    let picture = window.get_all_by_role(Role::Image).next().unwrap().rect();
    assert!(picture.height() > 200.0, "{picture:?}");
    window.hover_at(picture.center());
    window.run_steps(3);
    assert!(
        says(&window, "0:15.0 · 22.1 kHz · −"),
        "{:?}",
        texts(&window)
    );
}

#[test]
fn keys_do_what_the_wheel_does() {
    let (mut window, _dir, _path) = with_spectrogram();
    let range = |window: &Window| window.state().picture().view().unwrap().range();
    let whole = range(&window);
    window
        .get_by_role_and_label(Role::Image, "Spectrogram")
        .focus();
    window.run_steps(2);
    for _ in 0..4 {
        window.key_press(Key::Plus);
        window.run_steps(2);
    }
    let near = range(&window);
    assert!((near.end - near.start) * 4 < whole.end, "{near:?}");
    window.key_press(Key::ArrowRight);
    window.run_steps(2);
    assert!(range(&window).start > near.start);
    window.key_press(Key::PageUp);
    window.run_steps(2);
    assert!(window.state().picture().view().unwrap().hz_at(1.0) < 44_100.0);
    window.key_press(Key::Num0);
    window.run_steps(2);
    assert_eq!(range(&window), whole);
    let at = window
        .get_by_role_and_label(Role::Image, "Spectrogram")
        .rect()
        .center();
    window.hover_at(at);
    window.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, 3.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    });
    window.run_steps(12);
    assert!(range(&window).end < whole.end, "the wheel");
}

#[test]
fn a_newer_zoom_replaces_the_older() {
    let (mut window, _dir, _path) = with_spectrogram();
    window
        .get_by_role_and_label(Role::Image, "Spectrogram")
        .focus();
    window.run_steps(2);
    for _ in 0..12 {
        window.key_press(Key::Plus);
        window.step();
    }
    ready(&mut window);
    let picture = window.state().picture();
    let (view, detail) = (picture.view().unwrap().range(), picture.detail().unwrap());
    assert!(detail.start <= view.start && detail.end >= view.end);
    assert!(detail.end - detail.start < 30 * 88_200 / 4, "{detail:?}");
}

#[test]
fn a_missing_file_is_said_and_the_result_stays() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.5);
    let mut window = window("en-US");
    add(&mut window, path.clone(), 2);
    std::fs::remove_file(path.join("2.wav")).unwrap();
    window.get_by_label("2.wav. Not assessed").click();
    window.run_steps(2);
    ready(&mut window);
    assert!(says(&window, "The spectrogram cannot be shown"));
    assert!(says(&window, "the track is too short."));
}

#[test]
fn another_track_brings_its_own_spectrogram() {
    let dir = tempdir().unwrap();
    let path = dir.path().to_owned();
    std::fs::write(path.join("1.wav"), light_wav(20.0)).unwrap();
    std::fs::write(path.join("2.wav"), light_wav(10.0)).unwrap();
    let mut window = window("en-US");
    add(&mut window, path, 2);
    ready(&mut window);
    window.get_by_label("2.wav. No indications").click();
    window.run_steps(2);
    ready(&mut window);
    let view = window.state().picture().view().unwrap();
    assert_eq!(view.range().end, 882_000);
}

#[test]
fn language_changes_at_once_and_is_kept() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("settings.toml");
    let settings = Settings {
        language: Some("en-US".to_owned()),
        ..Settings::default()
    };
    let mut window = window_with(settings, settings_in(file.clone()));
    window.run_steps(2);
    window.get_by_label("Settings").click();
    window.run_steps(3);
    window.get_by_role(Role::ComboBox).click();
    window.run_steps(3);
    window.get_by_label("Español").click();
    window.run_steps(3);
    assert!(says(&window, "Ajustes"), "{:?}", texts(&window));
    window.get_by_label("Cerrar").click();
    window.run_steps(3);
    assert!(says(&window, "Suelta aquí un disco"));
    // The file is written by the time the application has ended.
    drop(window);
    let (kept, problem) = Settings::load(&file);
    assert_eq!(kept.language.as_deref(), Some("es-ES"));
    assert!(problem.is_none());
}

#[test]
fn settings_that_cannot_be_kept_are_said() {
    let dir = tempdir().unwrap();
    let folder = dir.path().join("settings");
    let settings = Settings {
        language: Some("en-US".to_owned()),
        ..Settings::default()
    };
    let mut window = window_with(settings, settings_in(folder.join("settings.toml")));
    let wait = |window: &mut Window, done: &dyn Fn(&Window) -> bool| {
        let start = std::time::Instant::now();
        while !done(window) {
            window.step();
            assert!(start.elapsed().as_secs() < 10, "{:?}", texts(window));
        }
    };
    // It could be written at the start, and then no longer.
    wait(&mut window, &|_| std::fs::remove_dir(&folder).is_ok());
    std::fs::write(&folder, "").unwrap();
    window.run_steps(2);
    window.get_by_label("Settings").click();
    window.run_steps(3);
    window.get_by_label("Close").click();
    wait(&mut window, &|w| says(w, "The settings cannot be saved"));
}

#[test]
fn about_shows_the_attribution_and_its_link() {
    for (language, button) in [("en-US", "About"), ("es-ES", "Acerca de")] {
        let mut window = window(language);
        window.run_steps(2);
        window.get_by_label(button).click();
        window.run_steps(3);
        // As NOTICE asks, in every language.
        assert!(says(
            &window,
            "Fauste Audio Inspector by Marc Sánchez Fauste"
        ));
        assert!(says(
            &window,
            "https://github.com/sanchezfauste/fauste-audio-inspector"
        ));
        assert!(says(&window, "GPL-3.0-or-later"));
        assert!(says(&window, env!("CARGO_PKG_VERSION")));
        window.key_press(Key::Escape);
        window.run_steps(3);
        assert!(!says(&window, "GPL-3.0-or-later"));
    }
}

#[test]
fn a_missing_file_is_said_in_the_language_of_the_window() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.5);
    let mut window = window("es-ES");
    add(&mut window, path.clone(), 2);
    std::fs::remove_file(path.join("2.wav")).unwrap();
    window.get_by_label("2.wav. No evaluado").click();
    window.run_steps(2);
    ready(&mut window);
    assert!(says(&window, "No se puede mostrar el espectrograma"));
    assert!(!says(&window, "could not be read"), "{:?}", texts(&window));
}

#[test]
fn a_closer_look_that_fails_leaves_the_picture() {
    let (mut window, _dir, path) = with_spectrogram();
    std::fs::remove_file(path.join("1.wav")).unwrap();
    zoom_in(&mut window, 8);
    ready(&mut window);
    window.get_by_role_and_label(Role::Image, "Spectrogram");
    assert!(says(&window, "The spectrogram cannot be shown closer"));
}

#[test]
fn a_file_that_got_shorter_is_not_read_for_ever() {
    let (mut window, _dir, path) = with_spectrogram();
    std::fs::write(path.join("1.wav"), light_wav(5.0)).unwrap();
    zoom_in(&mut window, 4);
    ready(&mut window);
}

fn zoom_in(window: &mut Window, times: usize) {
    window
        .get_by_role_and_label(Role::Image, "Spectrogram")
        .focus();
    window.run_steps(2);
    for _ in 0..times {
        window.key_press(Key::Plus);
        window.run_steps(2);
    }
}

#[test]
fn a_folder_that_cannot_be_written_is_said_at_the_start() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("in-the-way"), "").unwrap();
    let file = dir.path().join("in-the-way/settings.toml");
    let settings = Settings {
        language: Some("en-US".to_owned()),
        ..Settings::default()
    };
    let mut window = window_with(settings, settings_in(file));
    let start = std::time::Instant::now();
    while !says(&window, "The settings cannot be saved") {
        window.step();
        assert!(start.elapsed().as_secs() < 10, "{:?}", texts(&window));
    }
}

#[test]
fn starting_writes_no_settings() {
    let dir = tempdir().unwrap();
    let window = window_with(
        Settings::default(),
        settings_in(dir.path().join("settings.toml")),
    );
    drop(window);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn keys_do_nothing_behind_a_dialog() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    let mut window = window("en-US");
    add(&mut window, path, 2);
    let first = window.state().selected();
    window.get_by_label("Settings").click();
    window.run_steps(3);
    window.key_press(Key::ArrowDown);
    window.run_steps(3);
    assert_eq!(window.state().selected(), first);
}

#[test]
fn every_control_has_a_name() {
    let (mut window, _dir, _path) = with_spectrogram();
    window.get_by_role_and_label(Role::ComboBox, "Channels");
    window.get_by_label("Settings").click();
    window.run_steps(3);
    window.get_by_role_and_label(Role::ComboBox, "Language");
    window.get_by_role_and_label(Role::Slider, "Spectrogram, darkest level");
    window.get_by_role_and_label(Role::Slider, "Spectrogram, lightest level");
}

#[test]
fn an_album_and_what_is_worth_a_listen_are_shown() {
    let (_dir, path) = folder(&["2.wav"], 1.0);
    // 10 ms of silence in the middle.
    let mut skips = wav(1.0);
    skips[80_044..80_044 + 1764].fill(0);
    std::fs::write(path.join("1.wav"), skips).unwrap();
    let list = "00112233445566778899aabbccddeeff *1.wav\n";
    std::fs::write(path.join("a.md5"), list).unwrap();
    let mut window = window("en-US");
    add(&mut window, path.clone(), 2);
    let start = std::time::Instant::now();
    while window.state().session().album(&path).is_none() {
        window.step();
        assert!(start.elapsed().as_secs() < 240, "it never ended");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    window.run_steps(3);
    let folder = path.file_name().unwrap().to_string_lossy().into_owned();
    window.get_by_label(&format!("{folder}. Files changed since"));
    window.get_by_label("1.wav. Not assessed").click();
    window.run_steps(3);
    assert!(says(&window, "Worth a listen"));
    assert!(says(
        &window,
        "falls to complete silence for an instant at 0:00"
    ));
    assert!(says(&window, "a.md5: these files are not exactly those"));
    assert!(says(&window, "Editing the tags"));
    // Each button says what it shows.
    let show = "Show: The sound falls to complete silence";
    let shows = texts(&window)
        .iter()
        .filter(|t| t.starts_with(show))
        .count();
    assert_eq!(shows, 1);
}

#[test]
fn the_mastering_is_shown_and_the_picture_can_be_changed() {
    let (mut window, _dir, _) = with_spectrogram();
    ready(&mut window);
    assert!(says(&window, "How is it mastered?"));
    assert!(says(&window, "Its peaks stand out"));
    for (choice, picture) in [
        ("Loudness", "Loudness along the track, between"),
        (
            "Average spectrum",
            "Average spectrum, with the most sound around",
        ),
        ("Spectrogram", "Spectrogram"),
    ] {
        window.get_by_role_and_label(Role::Button, choice).click();
        window.run_steps(3);
        let images = window.query_all_by_role(Role::Image);
        let named = |n: egui_kittest::Node<'_>| {
            n.accesskit_node()
                .label()
                .is_some_and(|label| label.contains(picture))
        };
        assert_eq!(images.filter(|n| named(*n)).count(), 1, "{picture}");
    }
}

#[test]
fn a_track_too_short_to_draw_says_so() {
    let (_dir, path) = folder(&["a.wav"], 0.3);
    let mut window = window("en-US");
    add(&mut window, path, 1);
    window
        .get_by_role_and_label(Role::Button, "Loudness")
        .click();
    window.run_steps(3);
    assert!(says(&window, "There is nothing to draw"));
}

#[test]
fn an_album_has_its_dynamic_range() {
    let (_dir, path) = folder(&[], 0.0);
    for name in ["a.wav", "b.wav"] {
        std::fs::write(path.join(name), light_wav(4.0)).unwrap();
    }
    let mut window = window("en-US");
    add(&mut window, path.clone(), 2);
    let start = std::time::Instant::now();
    while window.state().session().album(&path).is_none() {
        window.step();
        assert!(start.elapsed().as_secs() < 240, "it never ended");
    }
    window.run_steps(3);
    assert!(says(&window, " of the whole is "));
}

#[test]
fn everything_fits_in_the_smallest_window() {
    let (_dir, path) = folder(&[], 0.0);
    std::fs::write(path.join("a.wav"), light_wav(6.0)).unwrap();
    for language in LOCALES.iter().map(|locale| locale.tag) {
        let mut window = window(language);
        window.set_size(egui::vec2(720.0, 480.0));
        add(&mut window, path.clone(), 1);
        ready(&mut window);
        for role in [Role::Button, Role::Image, Role::ComboBox] {
            for node in window.query_all_by_role(role) {
                let rect = node.rect();
                let name = node.accesskit_node().label();
                assert!(rect.right() <= 720.0, "{language}: {name:?} at {rect:?}");
            }
        }
    }
}

/// Writes in the box that finds tracks, as a person does.
fn find(window: &mut Window, words: &str) {
    window.get_by_label("Find by name").click();
    window.run_steps(2);
    window.get_by_label("Find by name").type_text(words);
    window.run_steps(3);
}

/// A window that keeps everything in a folder.
fn window_in(home: &std::path::Path, keep_list: bool) -> Window {
    let settings = Settings {
        language: Some("en-US".to_owned()),
        keep_list,
        ..Settings::default()
    };
    let files = Files {
        settings: Some(home.join("settings.toml")),
        list: Some(home.join("list")),
        cache: Some(home.join("cache")),
    };
    window_with(settings, files)
}

fn wait(window: &mut Window, done: impl Fn(&Window) -> bool) {
    let start = std::time::Instant::now();
    while !done(window) {
        window.step();
        assert!(start.elapsed().as_secs() < 240, "{:?}", texts(window));
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    window.run_steps(3);
}

#[test]
fn the_list_is_there_the_next_time() {
    let home = tempdir().unwrap();
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    let mut first = window_in(home.path(), true);
    add(&mut first, path, 2);
    drop(first);
    let mut second = window_in(home.path(), true);
    let has_all = |w: &Window, tracks| {
        let session = w.state().session();
        session.tracks().len() == tracks && idle(session)
    };
    wait(&mut second, |w| has_all(w, 2));
    second.get_by_label("1.wav. Not assessed").click();
    second.run_steps(2);
    second.key_press(Key::Delete);
    second.run_steps(3);
    drop(second);
    let mut third = window_in(home.path(), true);
    wait(&mut third, |w| has_all(w, 1));
    third.get_by_label("Clear list").click();
    third.run_steps(3);
    drop(third);
    let mut last = window_in(home.path(), true);
    last.run_steps(3);
    assert!(says(&last, "Drop an album or some files here"));
}

#[test]
fn the_list_is_not_kept_with_the_setting_off() {
    let home = tempdir().unwrap();
    let (_dir, path) = folder(&["1.wav"], 0.1);
    let mut first = window_in(home.path(), true);
    add(&mut first, path.clone(), 1);
    let list = home.path().join("list");
    wait(&mut first, |_| list.exists());
    first.get_by_label("Settings").click();
    first.run_steps(3);
    first
        .get_by_label("Keep the list for the next time")
        .click();
    first.run_steps(3);
    first.get_by_label("Close").click();
    first.run_steps(3);
    add(&mut first, path, 1);
    drop(first);
    assert!(!list.exists());
    let (kept, _) = Settings::load(&home.path().join("settings.toml"));
    assert!(!kept.keep_list);
}

#[test]
fn what_is_added_is_chosen() {
    let home = tempdir().unwrap();
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    let (_other, other) = folder(&["3.wav", "4.wav"], 0.1);
    let mut window = window_in(home.path(), true);
    add(&mut window, path, 2);
    // All of the name: that of the folder is made at random.
    find(&mut window, "2.wav");
    assert!(!says(&window, "1.wav. Not assessed"));
    add(&mut window, other, 4);
    let id = window.state().selected().unwrap();
    let track = window.state().session().track(id).unwrap();
    assert_eq!(track.path.file_name().unwrap(), "3.wav");
    // It can be seen, whatever was looked for before.
    window.get_by_label("3.wav. Not assessed");
}

#[test]
fn stored_results_are_forgotten_from_the_settings() {
    let home = tempdir().unwrap();
    let (_dir, path) = folder(&["1.wav"], 0.1);
    let song = std::fs::File::options()
        .write(true)
        .open(path.join("1.wav"));
    let hour = std::time::Duration::from_secs(3600);
    let before = std::time::SystemTime::now() - hour;
    song.unwrap().set_modified(before).unwrap();
    let mut window = window_in(home.path(), true);
    add(&mut window, path, 1);
    let kept = || {
        std::fs::read_dir(home.path().join("cache"))
            .unwrap()
            .count()
    };
    assert_eq!(kept(), 1);
    window.get_by_label("Settings").click();
    wait(&mut window, |w| says(w, "Forget them (1 MB)"));
    window.get_by_label("Forget them (1 MB)").click();
    wait(&mut window, |w| says(w, "There are none"));
    assert_eq!(kept(), 0);
}

#[test]
fn the_box_finds_by_name() {
    let (_dir, path) = folder(&["rain.wav", "sun.wav"], 0.1);
    let mut window = window("en-US");
    add(&mut window, path, 2);
    find(&mut window, "sun.wav");
    window.get_by_label("sun.wav. Not assessed");
    assert!(!says(&window, "rain.wav. Not assessed"));
    find(&mut window, "set");
    assert!(says(&window, "No track matches"), "{:?}", texts(&window));
}

#[test]
fn a_choice_shows_only_its_tracks() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    std::fs::write(path.join("3.wav"), &wav(0.5)[..30_000]).unwrap();
    let mut window = window("en-US");
    add(&mut window, path, 3);
    assert!(says(&window, "Everything (3)"), "{:?}", texts(&window));
    window.get_by_label("What to show").click();
    window.run_steps(3);
    window.get_by_label("Needs attention (1)").click();
    window.run_steps(3);
    window.get_by_label("3.wav. Damaged");
    assert!(!says(&window, "1.wav. Not assessed"));
}

#[test]
fn keys_in_the_box_take_nothing_off() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    let mut window = window("en-US");
    add(&mut window, path, 2);
    let chosen = window.state().selected();
    find(&mut window, ".wav");
    for key in [Key::Home, Key::Delete, Key::ArrowDown, Key::End] {
        window.key_press(key);
        window.run_steps(3);
    }
    assert_eq!(window.state().session().tracks().len(), 2);
    assert_eq!(window.state().selected(), chosen);
}

#[test]
fn the_chosen_track_is_in_sight_with_its_folder() {
    let names: Vec<String> = (10..60).map(|n| format!("{n}.wav")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let (dir, path) = folder(&names, 0.05);
    let (other, second) = folder(&names, 0.05);
    let mut window = window("en-US");
    let in_sight = |window: &Window, dir: &TempDir| {
        let name = dir.path().file_name().unwrap().to_str().unwrap();
        assert!(says(window, name), "{:?}", texts(window));
        assert!(says(window, "10.wav. Not assessed"), "{:?}", texts(window));
    };
    add(&mut window, path, 50);
    in_sight(&window, &dir);
    add(&mut window, second, 100);
    in_sight(&window, &other);
}

#[test]
fn delete_takes_off_only_what_is_on_show() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    std::fs::write(path.join("3.wav"), &wav(0.5)[..30_000]).unwrap();
    let mut window = window("en-US");
    add(&mut window, path, 3);
    window.get_by_label("What to show").click();
    window.run_steps(3);
    window.get_by_label("Needs attention (1)").click();
    window.run_steps(3);
    window.get_by_label("3.wav. Damaged").click();
    window.run_steps(3);
    for _ in 0..3 {
        window.key_press(Key::Delete);
        window.run_steps(3);
    }
    assert_eq!(window.state().session().tracks().len(), 2);
}

#[test]
fn keys_do_nothing_behind_an_open_choice() {
    let (_dir, path) = folder(&["1.wav", "2.wav"], 0.1);
    let mut window = window("en-US");
    add(&mut window, path, 2);
    let chosen = window.state().selected();
    window.get_by_label("What to show").click();
    window.run_steps(3);
    for key in [Key::ArrowDown, Key::Delete] {
        window.key_press(key);
        window.run_steps(3);
    }
    assert_eq!(window.state().selected(), chosen);
    assert_eq!(window.state().session().tracks().len(), 2);
}

#[test]
fn a_list_without_tracks_can_be_cleared() {
    let home = tempdir().unwrap();
    let (_dir, path) = folder(&["1.wav"], 0.1);
    let mut window = window_in(home.path(), true);
    add(&mut window, path, 1);
    window.key_press(Key::Delete);
    window.run_steps(3);
    assert!(says(&window, "Drop an album or some files here"));
    window.get_by_label("Clear list").click();
    window.run_steps(3);
    assert!(window.state().session().library().added.is_empty());
    assert!(window.query_by_label("Clear list").is_none());
}

#[test]
fn a_kept_result_says_so_and_can_be_checked_again() {
    let home = tempdir().unwrap();
    let (_dir, path) = folder(&["1.wav"], 0.1);
    let hour = std::time::Duration::from_secs(3600);
    let song = std::fs::File::options()
        .write(true)
        .open(path.join("1.wav"));
    let before = std::time::SystemTime::now() - hour;
    song.unwrap().set_modified(before).unwrap();
    let mut first = window_in(home.path(), true);
    add(&mut first, path, 1);
    assert!(!says(&first, "the last time it was read"));
    drop(first);
    let mut second = window_in(home.path(), true);
    wait(&mut second, |w| says(w, "the last time it was read"));
    second.get_by_label("Analyse again").click();
    wait(&mut second, |w| !says(w, "the last time it was read"));
}

#[test]
fn the_button_offers_what_can_be_saved() {
    let (dir, path) = folder(&["01.wav", "02.wav"], 0.2);
    let mut window = window("en-US");
    add(&mut window, path, 2);
    wait(&mut window, |w| {
        w.state().session().album(dir.path()).is_some()
    });
    window.get_by_label("Save").click();
    window.run_steps(3);
    window.get_by_label("Report of this track");
    window.get_by_label("Picture");
    window.get_by_label("Report of its album");
    window.key_press(Key::Escape);
    window.run_steps(3);
    assert!(!says(&window, "Report of this track"));

    // A track that was not read has nothing to save.
    std::fs::write(dir.path().join("00.wav"), "no audio").unwrap();
    add(&mut window, dir.path().join("00.wav"), 3);
    window.get_by_label("00.wav");
    assert!(
        window.query_by_label("Save").is_none(),
        "{:?}",
        texts(&window)
    );
}

fn first_track(window: &Window) -> Export {
    let track = &window.state().session().tracks()[0];
    Export::Track(Found::of(track).unwrap(), None)
}

#[test]
fn what_was_saved_is_said() {
    let (_dir, path) = folder(&["a.wav"], 0.2);
    let out = tempdir().unwrap();
    let mut window = window("es-ES");
    add(&mut window, path, 1);
    let (export, ctx) = (first_track(&window), window.ctx.clone());
    window.state_mut().save(&ctx, export, out.path().join("a"));
    wait(&mut window, |w| says(w, "Guardado en"));
    let place = out.path().join("a.txt");
    assert!(says(&window, &place.display().to_string()));
    let written = std::fs::read_to_string(place).unwrap();
    assert!(written.contains("¿Por qué?") || written.contains("Todas las cifras"));
    // It can be put away.
    window.get_by_label("Cerrar").click();
    window.run_steps(3);
    assert!(!says(&window, "Guardado en"));
}

#[test]
fn what_could_not_be_saved_is_said() {
    let (_dir, path) = folder(&["a.wav"], 0.2);
    let mut window = window("en-US");
    add(&mut window, path, 1);
    let (export, ctx) = (first_track(&window), window.ctx.clone());
    let nowhere = PathBuf::from("/nowhere/at/all.txt");
    window.state_mut().save(&ctx, export, nowhere);
    wait(&mut window, |w| says(w, "It could not be saved"));
}

#[test]
fn a_window_that_closes_ends_what_it_saves() {
    let (_dir, path) = folder(&["a.wav"], 1.0);
    let out = tempdir().unwrap();
    let mut window = window("en-US");
    add(&mut window, path, 1);
    let found = Found::of(&window.state().session().tracks()[0]).unwrap();
    let (picture, ctx) = (Export::Picture(found, (-120.0, 0.0)), window.ctx.clone());
    let place = out.path().join("a.png");
    window.state_mut().save(&ctx, picture, place.clone());
    drop(window);
    assert!(place.exists());
}
