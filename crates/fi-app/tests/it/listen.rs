//! The dialog to compare by ear, with a device that only keeps what it gets.

use std::sync::{Arc, Mutex};

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use fi_app::settings::Settings;
use fi_app::ui::Files;
use fi_listen::{Control, ListenError, Pair, Playing, Side, Sink};
use tempfile::{TempDir, tempdir};

use crate::support::wav;
use crate::window::{Window, add, says, window_with};

#[derive(Default)]
struct Shelf {
    is_missing: bool,
    pair: Mutex<Option<Pair>>,
    control: Mutex<Option<Arc<Control>>>,
}

impl Sink for Shelf {
    fn rate(&self, wanted: u32) -> Result<u32, ListenError> {
        if self.is_missing {
            return Err(ListenError::NoDevice);
        }
        Ok(wanted)
    }

    fn start(&self, pair: Pair, volume: f32) -> Result<Playing, ListenError> {
        let control = Arc::new(Control::new(volume));
        *self.pair.lock().unwrap() = Some(pair);
        *self.control.lock().unwrap() = Some(control.clone());
        Ok(Playing::new(control).0)
    }
}

impl Shelf {
    fn is_playing(&self) -> bool {
        let control = self.control.lock().unwrap();
        control.as_ref().unwrap().is_playing()
    }
}

fn opened(files: &[&str], shelf: &Arc<Shelf>) -> (TempDir, Window) {
    let folder = tempdir().unwrap();
    for name in files {
        std::fs::write(folder.path().join(name), wav(1.2)).unwrap();
    }
    let settings = Settings {
        language: Some("en-US".to_owned()),
        ..Settings::default()
    };
    let mut window = window_with(settings, Files::default());
    window.state_mut().set_sink(shelf.clone());
    add(&mut window, folder.path().to_owned(), files.len());
    window.get_by_label("Compare by ear").click();
    window.run_steps(3);
    (folder, window)
}

fn press(window: &mut Window, button: &str) {
    window.get_by_label(button).click();
    window.run_steps(3);
}

/// Prepares, and waits for it.
fn prepare(window: &mut Window) {
    press(window, "Prepare");
    let start = std::time::Instant::now();
    while says(window, "Preparing…") {
        window.step();
        assert!(start.elapsed().as_secs() < 240, "it never ended");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    window.run_steps(3);
}

#[test]
fn a_track_is_heard_next_to_its_mp3() {
    let shelf = Arc::new(Shelf::default());
    let (_folder, mut window) = opened(&["a.wav"], &shelf);
    prepare(&mut window);
    assert!(says(&window, "B is its MP3 at 128 kbps"));
    assert!(!shelf.is_playing(), "it waits to be asked");
    press(&mut window, "A");
    assert!(shelf.is_playing());
    press(&mut window, "Stop");
    assert!(!shelf.is_playing());
    window.key_press(Key::B);
    window.run_steps(3);
    assert!(shelf.is_playing());
    window.key_press(Key::Space);
    window.run_steps(3);
    assert!(!shelf.is_playing());
    let pair = shelf.pair.lock().unwrap().take().unwrap();
    assert_ne!(pair.side(Side::A), pair.side(Side::B));
}

#[test]
fn a_blind_test_says_nothing_until_its_end() {
    let shelf = Arc::new(Shelf::default());
    let (_folder, mut window) = opened(&["a.wav"], &shelf);
    prepare(&mut window);
    press(&mut window, "A");
    press(&mut window, "Start the blind test");
    assert!(!shelf.is_playing(), "it starts in silence");
    for round in 1..=16 {
        assert!(says(&window, &format!("Round {round} of 16")));
        assert!(!says(&window, "You were right"));
        press(&mut window, "X");
        window.key_press(Key::Escape);
        window.run_steps(3);
        press(&mut window, "X is A");
    }
    assert!(says(&window, "times out of 16."));
    assert!(says(&window, "Someone who guesses does as well or better"));
    assert!(!shelf.is_playing(), "the sound ends with the test");
    press(&mut window, "Another test");
    assert!(says(&window, "Round 1 of 16"));
    press(&mut window, "Leave the test");
    assert!(!says(&window, "You were right"), "left, it has no result");
}

#[test]
fn two_tracks_of_the_list_are_compared() {
    let shelf = Arc::new(Shelf::default());
    let (_folder, mut window) = opened(&["a.wav", "b.wav"], &shelf);
    let choice = window.get_by_role_and_label(Role::ComboBox, "Compare with");
    choice.click();
    window.run_steps(3);
    press(&mut window, "b.wav");
    prepare(&mut window);
    assert!(says(&window, "B is b.wav"));
    assert!(says(&window, "The louder one is turned down"));
}

#[test]
fn what_goes_wrong_is_said_and_the_dialog_stays() {
    let shelf = Arc::new(Shelf {
        is_missing: true,
        ..Shelf::default()
    });
    let (_folder, mut window) = opened(&["a.wav"], &shelf);
    prepare(&mut window);
    assert!(says(&window, "There is no sound device."));
    window.get_by_label("Prepare");
}

#[test]
fn closing_ends_the_sound() {
    let shelf = Arc::new(Shelf::default());
    let (folder, mut window) = opened(&["a.wav"], &shelf);
    prepare(&mut window);
    press(&mut window, "A");
    let control = shelf.control.lock().unwrap().take().unwrap();
    press(&mut window, "Close");
    // Nobody but this test keeps it any more.
    assert_eq!(Arc::strong_count(&control), 1);
    let left = std::fs::read_dir(folder.path()).unwrap();
    assert_eq!(left.count(), 1, "nothing is written next to the track");
    assert!(folder.path().join("a.wav").exists());
}
