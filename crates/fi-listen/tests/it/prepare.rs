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

/// Two files, compared from `start`: what is heard of them.
fn heard(a: &Passage, b: &Passage, start: f64) -> Result<Pair, ListenError> {
    let folder = tempfile::tempdir().unwrap();
    let plan = Plan {
        track: save(&folder, "a.wav", a),
        start,
        seconds: (a.frames() as f64 / f64::from(a.rate) - start).min(20.0),
        with: With::File(save(&folder, "b.wav", b)),
    };
    let shelf = Shelf::new(None);
    prepare(&plan, &shelf, 0.5, &AtomicBool::new(false))?.unwrap();
    let pair = shelf.pair.lock().unwrap().take();
    Ok(pair.unwrap())
}

#[test]
fn what_one_edition_lacks_is_heard_of_neither() {
    let second = RATE as usize;
    let whole = music(1, 10 * second);
    let without_end = part(&whole, 0, 8 * second + second / 2);
    let without_start = part(&whole, 3 * second / 2, 8 * second + second / 2);
    for (a, b) in [
        (&whole, &without_end),
        (&whole, &without_start),
        (&without_start, &whole),
        (&without_end, &whole),
    ] {
        let pair = heard(a, b, 0.0).unwrap();
        let (a, b) = (pair.side(Side::A), pair.side(Side::B));
        assert_eq!((a.frames(), b.frames()), (17 * second / 2, 17 * second / 2));
        assert!(difference(a, b) < -60.0, "{}", difference(a, b));
    }
}

#[test]
fn a_track_is_the_same_as_its_copy() {
    let second = RATE as usize;
    let short = music(1, 3 * second / 2);
    let mut hidden = music(1, 24 * second);
    for ear in &mut hidden.ears {
        ear[..19 * second].fill(0.0);
    }
    let mut opposite = music(1, 4 * second);
    opposite.ears[1] = opposite.ears[0].iter().map(|v| -v).collect();
    for (name, sound) in [("short", short), ("hidden", hidden), ("opposite", opposite)] {
        let pair = heard(&sound, &sound, 0.0).expect(name);
        let (a, b) = (pair.side(Side::A), pair.side(Side::B));
        assert!(a.ears[0].iter().any(|v| v.abs() > 0.01), "{name} is silent");
        assert!(difference(a, b) < -60.0, "{name}");
    }
}

#[test]
fn an_offset_does_not_make_two_recordings_alike() {
    let [a, b] = [1, 2].map(|seed| {
        let mut sound = music(seed, 4 * RATE as usize);
        sound.ears.iter_mut().flatten().for_each(|v| *v += 0.3);
        sound
    });
    assert!(matches!(heard(&a, &b, 0.0), Err(ListenError::Different)));
}

#[test]
fn a_file_that_declares_the_impossible_is_refused() {
    let sound = music(1, 4 * RATE as usize);
    let mut fast = sound.clone();
    fast.rate = 5_000_000;
    let huge = |value: f32| {
        let mut huge = sound.clone();
        huge.ears[0][9_000] = value;
        huge
    };
    for other in [fast, huge(f32::MAX), huge(1e5)] {
        let error = heard(&sound, &other, 0.0).err();
        assert!(matches!(error, Some(ListenError::Strange)), "{error:?}");
    }
}
