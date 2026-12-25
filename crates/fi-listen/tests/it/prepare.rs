use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use fi_listen::{
    Control, ListenError, Pair, Passage, Plan, Playing, Ready, Side, Sink, With, prepare,
};
use tempfile::TempDir;

use crate::support::{RATE, difference, music, part, wav};

/// A device that keeps what it is given to play.
struct Shelf {
    rate: Option<u32>,
    pair: Mutex<Option<Pair>>,
}

impl Shelf {
    fn new(rate: Option<u32>) -> Self {
        let pair = Mutex::new(None);
        Self { rate, pair }
    }
}

impl Sink for Shelf {
    fn rate(&self, wanted: u32) -> Result<u32, ListenError> {
        Ok(self.rate.unwrap_or(wanted))
    }

    fn start(&self, pair: Pair, volume: f32) -> Result<Playing, ListenError> {
        *self.pair.lock().unwrap() = Some(pair);
        Ok(Playing::new(Arc::new(Control::new(volume))).0)
    }
}

fn save(folder: &TempDir, name: &str, sound: &Passage) -> PathBuf {
    let path = folder.path().join(name);
    std::fs::write(&path, wav(sound)).unwrap();
    path
}

fn run(
    track: &Path,
    with: With,
    seconds: f64,
    shelf: &Shelf,
) -> Result<Option<Ready>, ListenError> {
    let plan = Plan {
        track: track.to_owned(),
        start: 1.0,
        seconds,
        with,
    };
    prepare(&plan, shelf, 0.5, &AtomicBool::new(false))
}

#[test]
fn a_track_and_its_mp3_wait_to_be_heard() {
    let folder = tempfile::tempdir().unwrap();
    let track = save(&folder, "a.wav", &music(1, 5 * RATE as usize));
    let shelf = Shelf::new(None);
    let ready = run(&track, With::Mp3(320), 3.0, &shelf).unwrap().unwrap();
    assert_eq!(ready.converted, None);
    assert!(!ready.playing.control.is_playing());
    let pair = shelf.pair.lock().unwrap().take().unwrap();
    let (a, b) = (pair.side(Side::A), pair.side(Side::B));
    assert_eq!((a.frames(), b.frames()), (3 * 44_100, 3 * 44_100));
    assert!(difference(a, b) < -20.0);
}

#[test]
fn two_editions_with_another_start_and_another_level() {
    let folder = tempfile::tempdir().unwrap();
    let whole = music(1, 7 * RATE as usize);
    let mut other = part(&whole, 40_000, 6 * RATE as usize);
    for ear in &mut other.ears {
        ear.iter_mut().for_each(|v| *v *= 0.5);
    }
    let track = save(&folder, "a.wav", &whole);
    let other = save(&folder, "b.wav", &other);
    let shelf = Shelf::new(Some(48_000));
    let ready = run(&track, With::File(other), 3.0, &shelf);
    assert_eq!(ready.unwrap().unwrap().converted, Some(48_000));
    let pair = shelf.pair.lock().unwrap().take().unwrap();
    let left = difference(pair.side(Side::A), pair.side(Side::B));
    assert!(left < -50.0, "{left}");
}

#[test]
fn what_cannot_be_compared_says_why() {
    let folder = tempfile::tempdir().unwrap();
    let long = 5 * RATE as usize;
    let track = save(&folder, "a.wav", &music(1, long));
    let other = save(&folder, "b.wav", &music(2, long));
    let mut high = music(1, long);
    high.rate = 96_000;
    let high = save(&folder, "c.wav", &high);
    let mut quiet = music(1, long);
    quiet.ears.iter_mut().for_each(|ear| ear.fill(0.0));
    let quiet = save(&folder, "d.wav", &quiet);
    let shelf = Shelf::new(None);
    let mp3 = || With::Mp3(128);
    let error = |track: &Path, with, seconds| run(track, with, seconds, &shelf).err();
    assert!(matches!(
        error(&track, mp3(), 0.5),
        Some(ListenError::Short)
    ));
    assert!(matches!(error(&high, mp3(), 1.0), Some(ListenError::Rate)));
    assert!(matches!(
        error(&quiet, mp3(), 1.0),
        Some(ListenError::Silence)
    ));
    let different = error(&track, With::File(other), 2.0);
    assert!(matches!(different, Some(ListenError::Different)));
    let gone = error(&track, With::File(folder.path().join("no.wav")), 2.0);
    assert!(matches!(gone, Some(ListenError::Open(_))));
}
