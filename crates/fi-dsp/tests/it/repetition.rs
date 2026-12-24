use fi_dsp::Repetition;

#[test]
fn a_signal_that_repeats_is_found_at_any_lag_in_range() {
    let mut repetition = Repetition::new(8192);
    for period in [700, 1000, 3001] {
        // A different value at every position of the period.
        let signal: Vec<f32> = (0..8192)
            .map(|n| ((n % period * 7919 % 104_729) as f32 * 0.37).sin())
            .collect();
        assert!(repetition.strongest(&signal, 512..6144) > 0.99, "{period}");
        let upside_down: Vec<f32> = signal
            .iter()
            .enumerate()
            .map(|(n, v)| if n / period % 2 == 0 { *v } else { -v })
            .collect();
        assert!(
            repetition.strongest(&upside_down, 512..6144) > 0.99,
            "{period}"
        );
    }
}

#[test]
fn noise_and_silence_do_not_repeat() {
    let mut repetition = Repetition::new(8192);
    let mut state = 1u32;
    let noise: Vec<f32> = (0..8192)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            state as f32 / u32::MAX as f32 - 0.5
        })
        .collect();
    assert!(repetition.strongest(&noise, 512..6144) < 0.2);
    assert_eq!(repetition.strongest(&[0.0; 8192], 512..6144), 0.0);
    assert_eq!(repetition.strongest(&[], 512..6144), 0.0);
}
