//! Every threshold of the detectors, in one versioned table (spec §5). They
//! are not configuration: changing one means calibrating again.

use fi_model::Trust;

/// Raised with every change below. `docs/technical/calibration.md` says how
/// each value was chosen.
pub const THRESHOLDS_VERSION: u32 = 1;

/// The version of a report. It grows with each change of what a [`Report`]
/// holds, or of what is measured or found: results that were kept with another
/// version are worked out again.
///
/// [`Report`]: crate::Report
pub const REPORT_VERSION: u32 = 1;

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

/// D1 and D4 on DSD: how far above a wall it has to stay quiet. Higher up,
/// the noise of DSD itself rises.
pub const DSD_QUIET_HZ: f32 = 3_000.0;

/// D6: how long a dropout lasts. Shorter is not heard; longer is a pause.
pub const DROPOUT_MIN_MS: usize = 1;
pub const DROPOUT_MAX_MS: usize = 500;
/// D6: the sound right before and after, with full scale at 1: -50 dBFS.
pub const DROPOUT_SOUND: f32 = 3.2e-3;
/// D7: how many equal samples in a row at 44.1 kHz, in proportion above.
pub const STUCK_MIN_FRAMES: usize = 32;
/// D7: nearer to the peak of its channel than this, it is clipping.
pub const STUCK_MAX_PEAK: f32 = 0.8;
/// D7: how much the wave moves around, from sample to sample. A slow quiet
/// wave stays at one value by itself.
pub const STUCK_MIN_MOTION: f32 = 2.5e-4;
/// D7: the fraction of flat samples around from which the wave is made so: a
/// square, one held on purpose, or one of few bits.
pub const STUCK_MAX_FLAT: f32 = 0.25;
/// D8: how far the sample is from where its neighbours put it.
pub const CLICK_MIN: f32 = 0.02;
/// D8: how many times that of any other sample around, and how far that is.
pub const CLICK_CLEARANCE: f32 = 10.0;
pub const CLICK_REACH: usize = 64;
/// D9: the sound in the first and last 10 ms: -40 and -30 dBFS.
pub const CUT_START: f32 = 1e-2;
pub const CUT_END: f32 = 3.2e-2;
/// D9: how much of the sound just before is left, if it does not fade.
pub const CUT_FADE: f32 = 0.5;
/// Clipping: how many equal samples in a row, at the highest or lowest level
/// of a channel, and how high that is at least: -1 dBFS.
pub const CLIP_MIN_FRAMES: u32 = 3;
pub const CLIP_LEVEL: f32 = 0.891;
/// Places kept of each kind; the rest are counted.
pub const MARKS_KEPT: usize = 16;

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
