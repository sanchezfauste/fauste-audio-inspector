use fi_listen::{ROUNDS, Score, Side, Trial};

#[test]
fn chance_is_that_of_a_coin() {
    let chance = |right| Score { right, rounds: 16 }.chance();
    assert_eq!(chance(0), 1.0);
    // The sum of the ways of getting them, of the 65 536 there are.
    for (right, ways) in [
        (16, 1.0),
        (15, 17.0),
        (14, 137.0),
        (12, 2517.0),
        (8, 39_203.0),
    ] {
        assert!((chance(right) - ways / 65_536.0).abs() < 1e-12, "{right}");
    }
}

#[test]
fn nothing_is_told_before_the_end() {
    let mut trial = Trial::drawn([Side::A, Side::B, Side::B]);
    for (round, answer) in [Side::A, Side::B, Side::A].into_iter().enumerate() {
        assert_eq!(trial.score(), None);
        assert_eq!(trial.round(), (round + 1, 3));
        trial.answer(answer);
    }
    let score = Score {
        right: 2,
        rounds: 3,
    };
    assert_eq!(trial.score(), Some(score));
    // Once it has ended, nothing changes it.
    trial.answer(Side::B);
    assert_eq!(trial.score(), Some(score));
}

#[test]
fn x_is_drawn_anew_in_each_test() {
    let mut of_a = 0;
    for _ in 0..200 {
        let mut trial = Trial::new().unwrap();
        for _ in 0..ROUNDS {
            of_a += usize::from(trial.x() == Side::A);
            trial.answer(Side::A);
        }
    }
    // 3200 coins: further from the half than this once in ten million times.
    assert!((1450..1750).contains(&of_a), "{of_a}");
}
