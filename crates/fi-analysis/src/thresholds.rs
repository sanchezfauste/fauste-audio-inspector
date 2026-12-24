//! Every threshold of the detectors, in one versioned table (spec §5). They
//! are not configuration: changing one means calibrating again.

use fi_model::Trust;

/// Raised with every change below. `docs/technical/calibration.md` says how
/// each value was chosen.
pub const THRESHOLDS_VERSION: u32 = 1;

/// The noise of rounding to 16 bits, with full scale at 1.
pub const ROUNDING_NOISE: f32 = 0.288_675_13 / 32_768.0;

/// D2: the lines compared, in Hz. Encoders spend few bits there, and most
/// lossy files still have content.
pub const FRAMING_BAND_HZ: (f32, f32) = (6_000.0, 15_500.0);
/// D2: below this median level the band holds nothing but rounding noise,
/// which alone gives 0.53.
pub const FRAMING_MIN_LEVEL: f32 = 0.7;
/// D2: a sound that repeats itself this closely, such as a steady click, can
/// look quantised at one alignment.
pub const FRAMING_MAX_REPETITION: f32 = 0.9;
/// D2: the score that makes an alignment stand out in one part.
pub const FRAMING_MIN_SCORE: f32 = 5.0;
/// D2: the parts that must share one alignment, at least, and as a fraction
/// of the parts assessed.
pub const FRAMING_MIN_PARTS: u32 = 3;
pub const FRAMING_MIN_SHARE: f32 = 0.1;

/// D1 and D4: how far the level falls at a wall, in dB.
pub const WALL_DROP_DB: f32 = 18.0;
/// D1 and D4: nothing above a wall may be this much louder than its foot.
pub const WALL_RISE_DB: f32 = 6.0;
/// D1 and D4: the sound needed below, in dB over rounding noise.
pub const CUTOFF_MIN_SOUND_DB: f32 = 20.0;
/// D1: where a wall is looked for. Higher up, converters have their own.
pub const CUTOFF_MIN_HZ: f32 = 10_000.0;
pub const CUTOFF_MAX_HZ: f32 = 20_500.0;
/// D1: how far the wall may move along the track.
pub const CUTOFF_SPREAD_HZ: f32 = 300.0;
/// D1 and D4: the parts that must show it, and as a fraction.
pub const CUTOFF_MIN_PARTS: u32 = 3;
pub const CUTOFF_MIN_SHARE: f32 = 0.5;

/// D3: the lowest band watched.
pub const HOLE_MIN_HZ: f32 = 10_000.0;
/// D3: a band is on, or off, at these levels over rounding noise.
pub const HOLE_ON_DB: f32 = 18.0;
pub const HOLE_OFF_DB: f32 = 3.0;
/// D3: how much the band below may fall meanwhile.
pub const HOLE_STEADY_DB: f32 = 6.0;
/// D3: falls per second that make a part count.
pub const HOLE_MIN_RATE: f32 = 2.0;
pub const HOLE_MIN_PARTS: u32 = 3;
pub const HOLE_MIN_SHARE: f32 = 0.25;

/// D4: where the wall of a lower rate lies, as a fraction of its highest
/// frequency.
pub const RATE_WALL_REACH: (f32, f32) = (0.94, 1.01);
/// D4: a band is empty below this level over rounding noise to 16 bits.
pub const EMPTY_MAX_DB: f32 = 6.0;

/// Parts of a track: one every so many seconds, or closer together in short
/// tracks to have about this many.
pub const PART_SECONDS: u64 = 10;
pub const USUAL_PARTS: u64 = 8;
/// A part is quiet below this level, with full scale at 1: -80 dBFS.
pub const QUIET_LEVEL: f32 = 1e-4;
/// V8: a shorter track, or fewer parts with enough sound, is not assessed.
pub const MIN_SECONDS: u64 = 5;
pub const MIN_ASSESSED_PARTS: usize = 4;

/// V9: what calibration allows. No genuine recording of high resolution was
/// available, so upsampling was not shown to be free of false results.
pub const TRUST: Trust = Trust {
    cutoff: true,
    framing: true,
    holes: true,
    upsampling: false,
};
