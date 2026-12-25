use std::sync::Arc;

use fi_listen::{Control, Mix, Pair, Passage, Side};

use crate::support::RATE;

/// A is steady at 0.5 and B at -0.5: a change that is not softened is a jump.
fn steady(frames: usize) -> (Mix, Arc<Control>) {
    let of = |level: f32| Passage {
        rate: RATE,
        ears: [vec![level; frames], vec![level; frames]],
    };
    let control = Arc::new(Control::new(1.0));
    let pair = Arc::new(Pair::of_copy(of(0.5), of(-0.5)));
    (Mix::new(pair, control.clone()), control)
}

fn take(mix: &mut Mix, frames: usize) -> Vec<f32> {
    (0..frames).map(|_| mix.next_frame()[0]).collect()
}

fn largest_jump(sound: &[f32]) -> f32 {
    let jumps = sound.windows(2).map(|two| (two[1] - two[0]).abs());
    jumps.fold(0.0, f32::max)
}

/// The frames in which nothing sounds.
fn gap(sound: &[f32]) -> usize {
    sound.iter().filter(|v| **v == 0.0).count()
}

#[test]
fn it_is_silent_until_it_is_asked() {
    let (mut mix, control) = steady(10_000);
    assert!(take(&mut mix, 500).iter().all(|v| *v == 0.0));
    control.play(Side::B);
    assert_eq!(take(&mut mix, 2_000).last(), Some(&-0.5));
    control.stop();
    assert_eq!(take(&mut mix, 2_000).last(), Some(&0.0));
}

#[test]
fn a_change_goes_through_silence_also_to_the_same() {
    let mut gaps = Vec::new();
    for to in [Side::A, Side::B] {
        let (mut mix, control) = steady(1_000_000);
        control.play(Side::A);
        take(&mut mix, 5_000);
        control.play(to);
        let sound = take(&mut mix, 5_000);
        assert!(largest_jump(&sound) < 0.01, "{}", largest_jump(&sound));
        gaps.push(gap(&sound));
    }
    assert!((441..=443).contains(&gaps[0]), "{gaps:?}");
    assert_eq!(gaps[0], gaps[1]);
}

#[test]
fn the_passage_starts_again_without_a_click() {
    let (mut mix, control) = steady(4_000);
    control.play(Side::A);
    let sound = take(&mut mix, 20_000);
    assert!(largest_jump(&sound) < 0.01);
    assert!(sound[15_000..].contains(&0.5));
}

#[test]
fn a_change_goes_on_from_the_same_point_and_a_stop_goes_back() {
    let (mut mix, control) = steady(40_000);
    control.play(Side::A);
    take(&mut mix, 10_000);
    control.play(Side::B);
    take(&mut mix, 10_000);
    assert!((control.share() - 0.5).abs() < 0.03, "{}", control.share());
    control.stop();
    take(&mut mix, 2_000);
    control.play(Side::B);
    take(&mut mix, 1_000);
    assert!(control.share() < 0.05, "{}", control.share());
}

#[test]
fn the_volume_moves_without_steps() {
    let (mut mix, control) = steady(1_000_000);
    control.play(Side::A);
    take(&mut mix, 5_000);
    control.set_volume(0.1);
    let sound = take(&mut mix, 20_000);
    assert!(largest_jump(&sound) < 0.01);
    assert!((sound.last().unwrap() - 0.05).abs() < 0.001);
}
