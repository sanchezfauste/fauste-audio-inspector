use fi_listen::{ListenError, Pair, Side};

use crate::support::{RATE, difference, music, part};

const MARGIN: usize = RATE as usize / 2;
const LONG: usize = 3 * RATE as usize;

#[test]
fn editions_are_lined_up_and_levelled() {
    let whole = music(1, LONG + 2 * MARGIN);
    for moved in [-20_000isize, 0, 777, 21_000] {
        let from = MARGIN.checked_add_signed(moved).unwrap();
        let mut a = part(&whole, from, LONG);
        for ear in &mut a.ears {
            ear.iter_mut().for_each(|v| *v *= 0.4);
        }
        let pair = Pair::of_editions(&a, &whole, MARGIN, MARGIN).unwrap();
        assert_eq!(pair.side(Side::A), &a, "the quieter one is left as it is");
        let left = difference(pair.side(Side::A), pair.side(Side::B));
        assert!(left < -60.0, "{moved}: {left}");
    }
}

#[test]
fn other_recordings_are_refused() {
    let (a, b) = (music(1, LONG), music(2, LONG + 2 * MARGIN));
    let pair = Pair::of_editions(&a, &b, MARGIN, MARGIN);
    assert!(matches!(pair, Err(ListenError::Different)));
}

#[test]
fn silence_is_not_compared() {
    let mut quiet = music(1, LONG + 2 * MARGIN);
    quiet.ears.iter_mut().for_each(|ear| ear.fill(0.0));
    let pair = Pair::of_editions(&music(1, LONG), &quiet, MARGIN, MARGIN);
    assert!(matches!(pair, Err(ListenError::Silence)));
}

#[test]
fn neither_goes_over_full_scale_and_both_go_down_alike() {
    let a = music(1, LONG);
    let mut b = a.clone();
    for ear in &mut b.ears {
        ear.iter_mut().for_each(|v| *v *= 4.0);
    }
    let loudest = |pair: &Pair, side| {
        let values = pair.side(side).ears.iter().flatten();
        values.fold(0.0f32, |peak, v| peak.max(v.abs()))
    };
    let pair = Pair::of_copy(a, b).at_rate(RATE).unwrap();
    let (a, b) = (loudest(&pair, Side::A), loudest(&pair, Side::B));
    assert!(b <= 1.0 && b > 0.99, "{b}");
    assert!((b / a - 4.0).abs() < 0.001);
}

#[test]
fn both_go_to_another_rate_with_their_length() {
    let a = music(1, LONG);
    let pair = Pair::of_copy(a.clone(), a).at_rate(48_000).unwrap();
    assert_eq!(pair.rate(), 48_000);
    let frames = pair.side(Side::A).frames();
    assert!(frames.abs_diff(3 * 48_000) <= 1, "{frames}");
    assert_eq!(pair.side(Side::A), pair.side(Side::B));
}
