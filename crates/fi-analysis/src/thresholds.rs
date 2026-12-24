//! Every threshold of the detectors, in one versioned table (spec §5). They
//! are not configuration: changing one means calibrating again.

/// Raised with every change below. Version 0 is not calibrated.
pub const THRESHOLDS_VERSION: u32 = 0;

/// The noise of rounding to 16 bits, with full scale at 1.
pub const ROUNDING_NOISE: f32 = 0.288_675_13 / 32_768.0;

/// D2: the lines compared, in Hz. Encoders spend few bits there, and most
/// lossy files still have content.
pub const FRAMING_BAND_HZ: (f32, f32) = (6_000.0, 15_500.0);
/// D2: below this median level the band holds nothing but rounding noise,
/// which alone gives 0.53.
pub const FRAMING_MIN_LEVEL: f32 = 0.7;
/// D2: a sound that repeats this closely after one or two blocks, such as a
/// steady click, can look quantised at one alignment.
pub const FRAMING_MAX_REPETITION: f32 = 0.9;
/// D2: the score that makes an alignment stand out in one part.
pub const FRAMING_MIN_SCORE: f32 = 3.5;
/// D2: the parts that must share one alignment, at least, and as a fraction
/// of the parts assessed.
pub const FRAMING_MIN_PARTS: u32 = 3;
pub const FRAMING_MIN_SHARE: f32 = 0.1;
