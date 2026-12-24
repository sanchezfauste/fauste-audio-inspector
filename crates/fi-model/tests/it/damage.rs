use fi_model::{Damage, Finding, FrameRange, Marks, is_cut_at_end};

fn marks(total: u32) -> Marks {
    Marks {
        ranges: vec![FrameRange { start: 1, end: 2 }; total.min(3) as usize],
        total,
    }
}

#[test]
fn d6_to_d8_many_of_them_are_part_of_the_recording() {
    let of = |total| Damage {
        dropouts: marks(total),
        stuck: marks(total),
        clicks: marks(total),
        ..Damage::default()
    };
    assert_eq!(of(0).dropouts(), Finding::None);
    assert_eq!(of(8).dropouts(), Finding::Places(&marks(8)));
    assert_eq!(of(9).dropouts(), Finding::Habit(9));
    assert_eq!(of(12).clicks(), Finding::Places(&marks(12)));
    assert_eq!(of(13).clicks(), Finding::Habit(13));
    assert_eq!(of(8).stuck(), Finding::Places(&marks(8)));
    assert_eq!(of(9).stuck(), Finding::Habit(9));
}

#[test]
fn d9_a_track_that_goes_on_in_the_next_is_not_cut() {
    let with = |starts_with_sound, ends_with_sound| Damage {
        starts_with_sound,
        ends_with_sound,
        ..Damage::default()
    };
    assert!(is_cut_at_end(&with(false, true), None));
    assert!(is_cut_at_end(&with(false, true), Some(&with(false, false))));
    assert!(!is_cut_at_end(&with(false, true), Some(&with(true, false))));
    assert!(!is_cut_at_end(&with(true, false), None));
}
