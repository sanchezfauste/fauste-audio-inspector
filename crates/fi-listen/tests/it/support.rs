//! Sound made up for the tests.

use fi_listen::Passage;

pub const RATE: u32 = 44_100;

/// Even over -1..1, and always the same for a seed.
pub fn random(seed: u64) -> impl FnMut() -> f32 {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 40) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

/// Struck chords over noise that follows them, up to the highest frequency.
pub fn music(seed: u64, frames: usize) -> Passage {
    let mut next = random(seed);
    let step = RATE as usize / 3;
    let mut ears = [vec![0.0f32; frames], vec![0.0f32; frames]];
    let mut notes = [220.0f32; 3];
    for at in 0..frames {
        if at % step == 0 {
            notes = notes.map(|_| 220.0 * 2f32.powf((12.0 * next()).round() / 12.0));
        }
        let time = (at % step) as f32 / RATE as f32;
        let fade = (-9.0 * time).exp();
        for (ear, side) in ears.iter_mut().zip([1.0, 0.7]) {
            let tones: f32 = notes
                .iter()
                .map(|hz| (std::f32::consts::TAU * hz * time).sin())
                .sum();
            ear[at] = fade * (0.12 * side * tones + 0.02 * next());
        }
    }
    Passage { rate: RATE, ears }
}

pub fn part(whole: &Passage, from: usize, frames: usize) -> Passage {
    let ears = whole
        .ears
        .clone()
        .map(|ear| ear[from..from + frames].to_vec());
    Passage {
        rate: whole.rate,
        ears,
    }
}

/// The share of the power of `a` that is not in `b`, in dB.
pub fn difference(a: &Passage, b: &Passage) -> f64 {
    let (mut of, mut left) = (0.0, 0.0);
    for (a, b) in a.ears.iter().flatten().zip(b.ears.iter().flatten()) {
        of += f64::from(*a).powi(2);
        left += f64::from(a - b).powi(2);
    }
    10.0 * (left / of).log10()
}

/// Floating-point WAV.
pub fn wav(sound: &Passage) -> Vec<u8> {
    let size = 8 * sound.frames() as u32;
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([3, 0, 2, 0]);
    out.extend(sound.rate.to_le_bytes());
    out.extend((8 * sound.rate).to_le_bytes());
    out.extend([8, 0, 32, 0]);
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for (left, right) in sound.ears[0].iter().zip(&sound.ears[1]) {
        out.extend(left.to_le_bytes());
        out.extend(right.to_le_bytes());
    }
    out
}
