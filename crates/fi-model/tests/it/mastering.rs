use fi_model::{Dynamics, Loudness, Marks, Mastering, Peak, Remark};

/// A usual track, of which nothing is said but its dynamics.
fn usual() -> Mastering {
    Mastering {
        true_peak: Some(Peak { value: -0.1, at: 0 }),
        dynamic_range: Some(10.0),
        correlation: Some(0.6),
        balance_db: Some(0.4),
        silent: vec![false; 2],
        offset: vec![0.0; 2],
        ..Mastering::default()
    }
}

fn said(change: impl Fn(&mut Mastering)) -> Vec<Remark> {
    let mut mastering = usual();
    change(&mut mastering);
    let remarks = mastering.remarks().into_iter();
    remarks
        .filter(|r| *r != Remark::Dynamics(Dynamics::Moderate))
        .collect()
}

#[test]
fn a_usual_track_has_nothing_to_remark() {
    assert_eq!(usual().remarks(), [Remark::Dynamics(Dynamics::Moderate)]);
}

#[test]
fn m1_clipping_is_said_from_ten_places_or_ten_samples() {
    let clipped = |total, longest| {
        said(|m| {
            m.clipping = Marks {
                ranges: Vec::new(),
                total,
            };
            m.clipped_longest = longest;
        })
    };
    assert_eq!(clipped(9, 9), []);
    assert_eq!(clipped(10, 3), [Remark::Clipped]);
    assert_eq!(clipped(1, 10), [Remark::Clipped]);
}

#[test]
fn m2_a_peak_over_the_limit_is_said_beyond_the_error_of_the_measure() {
    let peak = |value| said(|m| m.true_peak = Some(Peak { value, at: 7 }));
    assert_eq!(peak(0.3), []);
    assert_eq!(peak(0.9), [Remark::OverLimit(Peak { value: 0.9, at: 7 })]);
}

#[test]
fn m2_samples_over_the_limit_are_told_apart() {
    let peak = Peak { value: 1.0, at: 7 };
    let found = said(|m| (m.true_peak, m.sample_peak_db) = (Some(peak), Some(0.9)));
    assert_eq!(found, [Remark::SamplesOverLimit(peak)]);
}

#[test]
fn m3_only_loud_music_is_said_to_be_pushed() {
    for (integrated, expected) in [(-9.0, Dynamics::Pushed), (-14.1, Dynamics::Narrow)] {
        let mut mastering = usual();
        mastering.dynamic_range = Some(5.0);
        mastering.loudness = Some(Loudness {
            integrated,
            range: None,
            loudest: None,
        });
        assert_eq!(mastering.remarks(), [Remark::Dynamics(expected)]);
    }
}

#[test]
fn m3_dynamics_are_placed_by_their_rounded_value() {
    for (range, dynamics) in [
        (3.0, Dynamics::Narrow),
        (7.49, Dynamics::Narrow),
        (7.5, Dynamics::Moderate),
        (13.4, Dynamics::Moderate),
        (13.5, Dynamics::Wide),
    ] {
        let mut mastering = usual();
        mastering.dynamic_range = Some(range);
        assert_eq!(mastering.remarks(), [Remark::Dynamics(dynamics)], "{range}");
    }
}

#[test]
fn m4_two_identical_channels_are_mono() {
    assert_eq!(
        said(|m| (m.identical, m.correlation) = (true, Some(1.0))),
        [Remark::Mono]
    );
}

#[test]
fn m5_a_silent_or_quieter_channel_is_said() {
    let silent = |m: &mut Mastering| {
        m.silent = vec![false, true];
        (m.correlation, m.balance_db) = (None, None);
    };
    assert_eq!(said(silent), [Remark::SilentChannel(1)]);
    let quieter = |channel, db| Remark::QuieterChannel { channel, db };
    assert_eq!(said(|m| m.balance_db = Some(6.5)), [quieter(1, 6.5)]);
    assert_eq!(said(|m| m.balance_db = Some(-7.0)), [quieter(0, 7.0)]);
    assert_eq!(said(|m| m.balance_db = Some(5.9)), []);
}

#[test]
fn m6_opposite_channels_are_said() {
    assert_eq!(said(|m| m.correlation = Some(-0.51)), [Remark::Opposite]);
    assert_eq!(said(|m| m.correlation = Some(-0.5)), []);
}

#[test]
fn m7_an_offset_is_said_with_its_largest_channel() {
    assert_eq!(
        said(|m| m.offset = vec![0.001, -0.02]),
        [Remark::Offset(0.02)]
    );
    assert_eq!(said(|m| m.offset = vec![0.004, 0.0]), []);
}

#[test]
fn m8_silence_and_a_short_track_give_a_reason() {
    let mut mastering = usual();
    mastering.dynamic_range = None;
    assert_eq!(mastering.remarks(), [Remark::TooShort]);
    mastering.silent = vec![true, true];
    assert_eq!(mastering.remarks(), [Remark::Silent]);
}
