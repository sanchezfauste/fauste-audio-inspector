use std::sync::atomic::AtomicBool;

use fi_listen::{BITRATES, Passage, can_simulate, simulate};
use fi_model::Level;

use crate::support::{RATE, difference, music, part, wav};

#[test]
fn an_mp3_comes_back_in_its_place() {
    let sound = music(3, 4 * RATE as usize);
    let mut last = f64::MAX;
    for kbps in BITRATES {
        let through = simulate(&sound, kbps).unwrap();
        assert_eq!(through.frames(), sound.frames());
        let left = difference(&sound, &through);
        assert!(left > -90.0, "{kbps}: nothing changed");
        assert!(left < last, "{kbps}: {left} after {last}");
        last = left;
        // No other place is better, by one frame or by as many as LAME and the
        // decoder add.
        let at = |place: usize| {
            let through = part(&through, place, 20_000);
            difference(&part(&sound, 30_000, 20_000), &through)
        };
        let here = at(30_000);
        // One frame is only noticed where little else changes.
        let near = if kbps == 320 { 1 } else { 100 };
        for moved in [-1105i64, -577, -529, -near, near, 529, 577, 1105] {
            assert!(at((30_000 + moved) as usize) > here, "{kbps}: {moved}");
        }
    }
    // The ends too, where the encoder starts and stops.
    let through = simulate(&sound, 320).unwrap();
    let end = sound.frames() - 4_000;
    let left = difference(&part(&sound, end, 4_000), &part(&through, end, 4_000));
    assert!(left < -6.0, "{left}");
}

#[test]
fn an_mp3_holds_three_of_the_rates() {
    let hold = |rate: &u32| can_simulate(*rate);
    let rates = [32_000, 44_100, 48_000, 88_200, 96_000, 192_000];
    assert_eq!(rates.iter().filter(|rate| hold(rate)).count(), 3);
    let mut high = music(3, RATE as usize);
    high.rate = 96_000;
    assert!(simulate(&high, 128).is_err());
}

#[test]
fn a_passage_is_read_from_its_place() {
    let sound = music(5, 2 * RATE as usize);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("sound.wav");
    std::fs::write(&path, wav(&sound)).unwrap();
    let go = AtomicBool::new(false);
    let read = |start| Passage::read(&path, start, 1_000, &go).unwrap().unwrap();
    assert_eq!(read(30_000), part(&sound, 30_000, 1_000));
    // Out of the track there is silence.
    let early = read(-400);
    assert!(early.ears[0][..400].iter().all(|v| *v == 0.0));
    assert_eq!(early.ears[1][400..], sound.ears[1][..600]);
    let late = read(sound.frames() as i64 - 10);
    assert!(late.ears[0][10..].iter().all(|v| *v == 0.0));
    let stop = AtomicBool::new(true);
    assert!(Passage::read(&path, 0, 1_000, &stop).unwrap().is_none());
}

#[test]
fn the_detectors_notice_the_simulated_mp3() {
    let folder = tempfile::tempdir().unwrap();
    let whole = music(1, 12 * RATE as usize);
    let origin = |sound: &Passage| {
        let path = folder.path().join("a.wav");
        std::fs::write(&path, wav(sound)).unwrap();
        let report = fi_analysis::analyze(&path, &AtomicBool::new(false));
        report.unwrap().unwrap().lossy_origin
    };
    assert_eq!(origin(&whole), Level::NoIndications);
    assert_eq!(
        origin(&simulate(&whole, 128).unwrap()),
        Level::AlmostCertain
    );
}
