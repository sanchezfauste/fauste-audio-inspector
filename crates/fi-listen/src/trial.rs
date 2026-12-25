//! The blind test: rounds, answers and what they are worth. No sound here.

/// One of the two that are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}

/// The rounds of a test. With 16, someone who guesses gets 14 right once in
/// 500 times.
pub const ROUNDS: usize = 16;

/// A test that is going on. What X is in each round is drawn at its start.
#[derive(Clone)]
pub struct Trial {
    drawn: Vec<Side>,
    answers: Vec<Side>,
}

/// How a whole test went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    pub right: usize,
    pub rounds: usize,
}

impl Trial {
    /// Draws with the randomness of the system; `None` if it has none.
    pub fn new() -> Option<Self> {
        let mut lots = [0; ROUNDS];
        getrandom::fill(&mut lots).ok()?;
        Some(Self::drawn(
            lots.map(|lot| if lot & 1 == 0 { Side::A } else { Side::B }),
        ))
    }

    pub fn drawn(drawn: impl Into<Vec<Side>>) -> Self {
        let drawn = drawn.into();
        Self {
            drawn,
            answers: Vec::new(),
        }
    }

    /// What X is now. Only for the ears.
    pub fn x(&self) -> Side {
        let at = self.answers.len().min(self.drawn.len().saturating_sub(1));
        self.drawn.get(at).copied().unwrap_or(Side::A)
    }

    /// The round, from 1, and how many there are.
    pub fn round(&self) -> (usize, usize) {
        let rounds = self.drawn.len();
        ((self.answers.len() + 1).min(rounds), rounds)
    }

    pub fn answer(&mut self, side: Side) {
        if self.answers.len() < self.drawn.len() {
            self.answers.push(side);
        }
    }

    /// Only when every round has its answer.
    pub fn score(&self) -> Option<Score> {
        let rounds = self.drawn.len();
        let both = self.drawn.iter().zip(&self.answers);
        (self.answers.len() == rounds).then(|| Score {
            right: both.filter(|(drawn, answer)| drawn == answer).count(),
            rounds,
        })
    }
}

impl Score {
    /// How likely it is to do as well, or better, by guessing: from 0 to 1.
    pub fn chance(self) -> f64 {
        // The ways of getting so many right, from the one of getting none.
        let (mut ways, mut enough) = (1.0, 0.0);
        for right in 0..=self.rounds {
            if right >= self.right {
                enough += ways;
            }
            ways *= (self.rounds - right) as f64 / (right + 1) as f64;
        }
        enough / 2f64.powf(self.rounds as f64)
    }
}
