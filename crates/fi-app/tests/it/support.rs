//! Files and waits for the tests.

use std::time::{Duration, Instant};

use fi_app::session::Session;

/// A healthy WAV of noise at 44.1 kHz, 16 bits, stereo.
pub fn wav(seconds: f32) -> Vec<u8> {
    wav_at(44_100, seconds)
}

/// The same at 88.2 kHz, where codec framing is not looked for. That is most
/// of the work, and counting every step for the coverage makes it twenty
/// times slower.
pub fn light_wav(seconds: f32) -> Vec<u8> {
    wav_at(88_200, seconds)
}

fn wav_at(rate: u32, seconds: f32) -> Vec<u8> {
    let mut state = 1u32;
    let bytes = (rate as f32 * seconds) as usize * 4;
    let data: Vec<u8> = (0..bytes)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend(rate.to_le_bytes());
    out.extend((rate * 4).to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

/// Updates the session until `done`, as the window does at each frame.
pub fn until(session: &mut Session, done: impl Fn(&Session) -> bool) {
    let start = Instant::now();
    loop {
        session.update();
        if done(session) {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(240), "it never ended");
        std::thread::sleep(Duration::from_millis(2));
    }
}

pub fn idle(session: &Session) -> bool {
    let progress = session.progress();
    !progress.listing && progress.done == progress.all
}
