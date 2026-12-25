//! A passage as an MP3 would leave it.

use std::io::Write;
use std::num::NonZeroU32;
use std::sync::atomic::AtomicBool;

use mp3lame_encoder::{
    Bitrate, Builder, DualPcm, FlushNoGap, Mode, Quality, max_required_buffer_size,
};

use crate::{ListenError, Passage};

/// In kbps.
pub const BITRATES: [u32; 5] = [96, 128, 192, 256, 320];

/// Whether an MP3 holds this rate as it is.
pub fn can_simulate(rate: u32) -> bool {
    matches!(rate, 32_000 | 44_100 | 48_000)
}

/// How far the sound comes out after LAME and a decoder, in frames: 576 of the
/// one, and 529 of the other.
const DELAY: i64 = 1105;

/// The passage after LAME, at a constant bitrate, and its decoder: in the same
/// place and of the same length.
pub fn simulate(passage: &Passage, kbps: u32) -> Result<Passage, ListenError> {
    if !can_simulate(passage.rate) {
        return Err(ListenError::Rate);
    }
    let written = encode(passage, kbps)?;
    // The decoder reads files. This one goes away with the function.
    let failed = |error: std::io::Error| ListenError::Encoder(error.to_string());
    let mut file = tempfile::Builder::new()
        .suffix(".mp3")
        .tempfile()
        .map_err(failed)?;
    file.write_all(&written).map_err(failed)?;
    let go = AtomicBool::new(false);
    let read = Passage::read(file.path(), DELAY, passage.frames(), &go)?;
    let whole = read.filter(|read| read.rate == passage.rate);
    let whole = whole.map(|read| read.of_length(passage.frames()));
    whole.ok_or_else(|| ListenError::Encoder("something else came back".to_owned()))
}

fn encode(passage: &Passage, kbps: u32) -> Result<Vec<u8>, ListenError> {
    let failed = |error: &dyn std::fmt::Display| ListenError::Encoder(error.to_string());
    let bitrate = match kbps {
        96 => Bitrate::Kbps96,
        128 => Bitrate::Kbps128,
        192 => Bitrate::Kbps192,
        256 => Bitrate::Kbps256,
        320 => Bitrate::Kbps320,
        _ => return Err(ListenError::Rate),
    };
    // As the command of LAME does with these bitrates.
    let mut encoder = Builder::new()
        .ok_or_else(|| failed(&"no memory"))?
        .with_num_channels(2)
        .and_then(|it| it.with_sample_rate(passage.rate))
        // Left to itself, LAME takes a lower rate at the low bitrates.
        .and_then(|it| it.with_output_sample_rate(NonZeroU32::new(passage.rate)))
        .and_then(|it| it.with_brate(bitrate))
        .and_then(|it| it.with_mode(Mode::JointStereo))
        .and_then(|it| it.with_quality(Quality::VeryNice))
        .and_then(|it| it.with_to_write_vbr_tag(false))
        .and_then(Builder::build)
        .map_err(|e| failed(&e))?;
    // Some more, for the end of the passage to come out of the encoder.
    let [left, right] = passage.ears.clone().map(|mut ear| {
        ear.resize(ear.len() + 4 * 1152, 0.0);
        ear
    });
    let mut out = Vec::with_capacity(max_required_buffer_size(left.len()));
    let input = DualPcm {
        left: left.as_slice(),
        right: right.as_slice(),
    };
    encoder
        .encode_to_vec(input, &mut out)
        .map_err(|e| failed(&e))?;
    out.reserve(7200);
    encoder
        .flush_to_vec::<FlushNoGap>(&mut out)
        .map_err(|e| failed(&e))?;
    Ok(out)
}
