//! The analysis filterbank of an MP3 encoder (ISO/IEC 11172-3, long blocks):
//! a polyphase filterbank of 32 subbands, an 18-line MDCT in each, and the
//! butterflies that reduce aliasing between neighbours.

use std::f64::consts::PI;
use std::ops::Range;

/// The lines of one granule, which is also the number of alignments.
pub const MP3_LINES: usize = SUBBANDS * LINES;

const SUBBANDS: usize = 32;
/// MDCT lines in a subband.
const LINES: usize = 18;
/// Subband samples in an MDCT window.
const SLOTS: usize = 36;
const TAPS: usize = 512;
/// Samples that one granule depends on.
const REACH: usize = (SLOTS - 1) * SUBBANDS + TAPS;

/// The analysis filterbank, for a run of consecutive alignments at a time.
pub struct Mp3Filterbank {
    /// The prototype filter, newest sample first.
    prototype: Vec<f32>,
    /// For each subband, 64 factors.
    modulation: Vec<[f32; 64]>,
    /// For each line of an even and of an odd subband, 36 factors.
    mdct: [Vec<[f32; SLOTS]>; 2],
    /// One over the gain of each line for white noise.
    level: Vec<f32>,
}

impl Default for Mp3Filterbank {
    fn default() -> Self {
        Self::new()
    }
}

impl Mp3Filterbank {
    pub fn new() -> Self {
        let modulation = |k: usize| {
            std::array::from_fn(|i| {
                ((2 * k + 1) as f64 * (i as f64 - 16.0) * PI / 64.0).cos() as f32
            })
        };
        let mdct = |odd: bool| {
            let line = |m: usize| {
                std::array::from_fn(|s| {
                    let window = (PI / 36.0 * (s as f64 + 0.5)).sin();
                    let phase = PI / 72.0 * (2 * s + 1 + LINES) as f64 * (2 * m + 1) as f64;
                    // Odd subbands come out of the polyphase stage mirrored.
                    let sign = if odd && s % 2 == 1 { -1.0 } else { 1.0 };
                    (sign * window * phase.cos()) as f32
                })
            };
            (0..LINES).map(line).collect()
        };
        let mut bank = Self {
            prototype: prototype(),
            modulation: (0..SUBBANDS).map(modulation).collect(),
            mdct: [mdct(false), mdct(true)],
            level: vec![1.0; MP3_LINES],
        };
        // An impulse at the end of a run reaches each alignment through a
        // different sample, so the run adds up every line's response.
        let mut impulse = vec![0.0; Self::span(REACH)];
        if let Some(sample) = impulse.get_mut(REACH - 1) {
            *sample = 1.0;
        }
        let mut energy = vec![0.0f32; MP3_LINES];
        bank.analyze(&impulse, 0..SUBBANDS, |_, lines| {
            for (e, l) in energy.iter_mut().zip(lines) {
                *e += l * l;
            }
        });
        bank.level = energy.iter().map(|e| 1.0 / e.sqrt()).collect();
        bank
    }

    /// Samples needed for `alignments` consecutive alignments.
    pub fn span(alignments: usize) -> usize {
        alignments + REACH - 1
    }

    /// Calls `each` with every alignment that fits in `input`, from 0 on, and
    /// its lines in `subbands`, 18 for each. White noise of unit variance
    /// gives lines of unit variance.
    pub fn analyze(
        &self,
        input: &[f32],
        subbands: Range<usize>,
        mut each: impl FnMut(usize, &[f32]),
    ) {
        // The butterflies need the neighbours.
        let first = subbands.start.saturating_sub(1);
        let last = (subbands.end + 1).min(SUBBANDS);
        let bands = first..last;
        let skip = (subbands.start - first) * LINES;
        let wanted = subbands.len() * LINES;

        let signals: Vec<Vec<f32>> = self.polyphase(input, bands.clone());
        let mut lines = vec![0.0f32; bands.len() * LINES];
        let alignments = (input.len() + 1).saturating_sub(REACH);
        for alignment in 0..alignments {
            for ((band, signal), out) in bands
                .clone()
                .zip(&signals)
                .zip(lines.as_chunks_mut::<LINES>().0)
            {
                let mut slots = [0.0f32; SLOTS];
                let samples = signal.iter().skip(alignment).step_by(SUBBANDS);
                slots.iter_mut().zip(samples).for_each(|(s, v)| *s = *v);
                let [even, odd] = &self.mdct;
                let factors = if band % 2 == 1 { odd } else { even };
                for (o, f) in out.iter_mut().zip(factors) {
                    *o = dot(f, &slots);
                }
            }
            reduce_aliasing(&mut lines);
            let levels = self.level.iter().skip(first * LINES);
            lines.iter_mut().zip(levels).for_each(|(l, v)| *l *= v);
            if let Some(lines) = lines.get(skip..skip + wanted) {
                each(alignment, lines);
            }
        }
    }

    /// The signal of each subband at every sample, without decimation.
    fn polyphase(&self, input: &[f32], bands: Range<usize>) -> Vec<Vec<f32>> {
        let factors: Vec<&[f32; 64]> = self
            .modulation
            .iter()
            .skip(bands.start)
            .take(bands.len())
            .collect();
        let mut signals = vec![Vec::with_capacity(input.len()); bands.len()];
        for window in input.windows(TAPS) {
            let mut folded = [0.0f32; 64];
            let mut newest_first = window.iter().rev();
            for taps in self.prototype.as_chunks::<64>().0 {
                for ((f, t), s) in folded.iter_mut().zip(taps).zip(&mut newest_first) {
                    *f += t * s;
                }
            }
            for (signal, factors) in signals.iter_mut().zip(&factors) {
                signal.push(dot(factors, &folded));
            }
        }
        signals
    }
}

fn dot<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// The eight butterflies between each pair of neighbouring subbands.
fn reduce_aliasing(lines: &mut [f32]) {
    const C: [f32; 8] = [
        -0.6, -0.535, -0.33, -0.185, -0.095, -0.041, -0.0142, -0.0037,
    ];
    let mut rest = lines;
    while rest.len() > LINES {
        let (below, above) = rest.split_at_mut(LINES);
        for ((u, d), c) in below.iter_mut().rev().zip(above.iter_mut()).zip(C) {
            let cs = 1.0 / (1.0 + c * c).sqrt();
            let ca = c * cs;
            (*u, *d) = (*u * cs + *d * ca, *d * cs - *u * ca);
        }
        rest = above;
    }
}

/// The window of the standard: 32 times the analysis window, in steps of
/// 2^-16. Its second half mirrors the first.
fn prototype() -> Vec<f32> {
    let scale = 1.0 / (65_536.0 * 32.0);
    let first = WINDOW.iter().map(|v| *v as f32 * scale);
    let second = WINDOW.iter().enumerate().take(TAPS / 2).skip(1).rev();
    let second = second.map(|(i, v)| {
        let sign = if i % 64 == 0 { scale } else { -scale };
        *v as f32 * sign
    });
    first.chain(second).collect()
}

#[rustfmt::skip]
const WINDOW: [i32; TAPS / 2 + 1] = [
    0, -1, -1, -1, -1, -1, -1, -2, -2, -2, -2, -3,
    -3, -4, -4, -5, -5, -6, -7, -7, -8, -9, -10, -11,
    -13, -14, -16, -17, -19, -21, -24, -26, -29, -31, -35, -38,
    -41, -45, -49, -53, -58, -63, -68, -73, -79, -85, -91, -97,
    -104, -111, -117, -125, -132, -139, -147, -154, -161, -169, -176, -183,
    -190, -196, -202, -208, 213, 218, 222, 225, 227, 228, 228, 227,
    224, 221, 215, 208, 200, 189, 177, 163, 146, 127, 106, 83,
    57, 29, -2, -36, -72, -111, -153, -197, -244, -294, -347, -401,
    -459, -519, -581, -645, -711, -779, -848, -919, -991, -1064, -1137, -1210,
    -1283, -1356, -1428, -1498, -1567, -1634, -1698, -1759, -1817, -1870, -1919, -1962,
    -2001, -2032, -2057, -2075, -2085, -2087, -2080, -2063, 2037, 2000, 1952, 1893,
    1822, 1739, 1644, 1535, 1414, 1280, 1131, 970, 794, 605, 402, 185,
    -45, -288, -545, -814, -1095, -1388, -1692, -2006, -2330, -2663, -3004, -3351,
    -3705, -4063, -4425, -4788, -5153, -5517, -5879, -6237, -6589, -6935, -7271, -7597,
    -7910, -8209, -8491, -8755, -8998, -9219, -9416, -9585, -9727, -9838, -9916, -9959,
    -9966, -9935, -9863, -9750, -9592, -9389, -9139, -8840, -8492, -8092, -7640, -7134,
    6574, 5959, 5288, 4561, 3776, 2935, 2037, 1082, 70, -998, -2122, -3300,
    -4533, -5818, -7154, -8540, -9975, -11455, -12980, -14548, -16155, -17799, -19478, -21189,
    -22929, -24694, -26482, -28289, -30112, -31947, -33791, -35640, -37489, -39336, -41176, -43006,
    -44821, -46617, -48390, -50137, -51853, -53534, -55178, -56778, -58333, -59838, -61289, -62684,
    -64019, -65290, -66494, -67629, -68692, -69679, -70590, -71420, -72169, -72835, -73415, -73908,
    -74313, -74630, -74856, -74992, 75038,
];
