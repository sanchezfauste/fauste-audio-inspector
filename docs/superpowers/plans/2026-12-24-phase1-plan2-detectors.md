# Phase 1 · Plan 2 — Detectors and Verdict Rules Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** From one pass over a file, measure cutoff, codec framing, band holes, upsampling and effective bits, and turn the measurements into the verdicts of spec §4.

**Architecture:** `fi-dsp` has the transforms (power spectrum, MDCT, MP3 hybrid filterbank) and knows nothing about files. `fi-analysis` streams a file from `fi-decode` through the five detectors and returns a `Report`. `fi-model` owns the evidence types and the pure rules V1–V11 that turn evidence into levels. Thresholds are provisional until plan 3, so no detector may yet contribute to `AlmostCertain` (V9).

**Tech Stack:** Rust 1.98.1, realfft 3.5.1; dev: proptest, tempfile.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`, §3.1, §3.5, §4, §5, §10.

**Position in Phase 1:** plan 2 of 5, on the interfaces plan 1 left: `Decoder`, `Block`, `Samples`, `Outcome`, `assess`.

## Findings this plan rests on

A throwaway prototype measured codec framing on short excerpts of six CD tracks and nine versions of each. Score: how far the best alignment stands out from all others, in robust standard deviations.

| Version | Score | Same alignment |
|---|---|---|
| Original | 1.8 to 3.3 | in at most 2 of 8 parts |
| MP3 128, 192 | 23 and above | 8 of 8 |
| MP3 256, V0 | 6 and above | 8 of 8 |
| MP3 320 | 13 to 35 on the best of left, right, mid and side (four tracks) | 7 or 8 of 8 |
| AAC 128, 256 | 16 and above | 7 or 8 of 8 |
| Vorbis q5 | 26 and above | changes along the track |

Trimming, a gain change and dither barely lower it. Resampling to 48 kHz erases it. Six tracks are a hint, not a calibration: plan 3 decides.

## Global Constraints

Those of plan 1, and:

- `fi-dsp` and `fi-analysis` have `#![deny(clippy::indexing_slicing)]`.
- Every threshold is a named constant in `crates/fi-analysis/src/thresholds.rs`, with a version number. None is in a `Config`.
- Memory does not grow with the length of the file, apart from one bounded record per part.
- Dependencies: `fi-analysis → {fi-decode, fi-dsp, fi-model}`; `fi-dsp` depends on no workspace crate.
- Branch `feat/phase1-detectors`.

## Review Focus

1. **Digital silence, or a file of zeros.** Expect: `NotAssessed`, no division by a zero spread, never a huge framing score. Task 5 (`silence_has_no_framing`), Task 8.
2. **Regular synthetic signals** (clicks every 1024 samples, pure tones, square waves). Expect: never `AlmostCertain`. Task 5 (`regular_signals_are_not_almost_certain`).
3. **A very short track.** Expect: `NotAssessed(TooShort)`, not "no indications". Task 8 (`v8_…`).
4. **Audio converted from DSD,** with noise that rises above 25 kHz. Expect: not upsampled. Task 7 (`rising_ultrasonic_noise_is_not_upsampling`).
5. **Mono, or two identical channels.** Expect: the silent side signal is ignored and the rest is assessed. Task 5 (`identical_channels_are_assessed`).

---

## File Structure

```
crates/fi-dsp/src/        lib.rs  window.rs  spectrum.rs  mdct.rs  mp3.rs
crates/fi-model/src/      evidence.rs  verdict.rs  report.rs        (new)
crates/fi-analysis/src/
  lib.rs                  analyze(), Report assembly
  parts.rs                where the parts of a track are, and their audio
  thresholds.rs           the versioned table
  cutoff.rs  framing.rs  holes.rs  upsampling.rs  bits.rs
crates/fi-analysis/tests/it/support/   synthetic music, codec simulation
crates/fi-analysis/examples/report.rs
```

---

### Task 1: Spectra and windows (`fi-dsp`)

**Interfaces — Produces:**

```rust
pub fn hann(len: usize) -> Vec<f32>;
pub fn sine(len: usize) -> Vec<f32>;
pub fn kbd(len: usize, alpha: f64) -> Vec<f32>;
pub fn vorbis(len: usize) -> Vec<f32>;

pub struct PowerSpectrum { /* plan, window, scratch */ }
impl PowerSpectrum {
    pub fn new(len: usize) -> Self;                    // Hann window
    pub fn bins(&self) -> usize;                       // len / 2 + 1
    /// Adds the power of one frame of `len` samples to `sum`. A full-scale
    /// sine reads 1.0 at its bin.
    pub fn add(&mut self, frame: &[f32], sum: &mut [f32]);
}
```

- [ ] **Step 1: Failing tests:** `a_full_scale_sine_reads_zero_db` (±0.1 dB at an exact bin); `noise_reads_the_same_at_every_bin` (±1 dB after 500 frames); `lapped_windows_keep_the_energy` (sine, KBD and Vorbis: `w[n]² + w[n + N]² = 1` within 1e-5, and symmetric).
- [ ] **Step 2:** `cargo test -p fi-dsp` → FAIL. **Step 3:** implement. **Step 4:** PASS and the gate.
- [ ] **Step 5: Commit** `feat(dsp): add windows and power spectra`

### Task 2: MDCT at every alignment

**Interfaces — Produces:**

```rust
/// MDCT of `lines` coefficients over windows of `2 * lines` samples, scaled
/// so that white noise of unit variance gives coefficients of unit variance.
pub struct Mdct { /* … */ }
impl Mdct {
    pub fn new(lines: usize, window: &[f32]) -> Self;
    pub fn transform(&mut self, input: &[f32], out: &mut [f32]);
}
```

- [ ] **Step 1: Failing tests:** `it_matches_the_definition` (against the direct sum, lines 64 and 1024, error < 1e-4); `white_noise_keeps_its_variance` (±3 %); `overlap_add_restores_the_signal` (with the test's own inverse).
- [ ] **Step 2–4:** FAIL, implement with an FFT of `lines / 2` complex points, PASS, gate.
- [ ] **Step 5: Commit** `feat(dsp): add the MDCT`

### Task 3: The MP3 filterbank at every alignment

**Interfaces — Produces:**

```rust
pub const MP3_LINES: usize = 576;
/// The long-block hybrid filterbank of an MP3 encoder (ISO 11172-3): the
/// polyphase filterbank, the 18-line MDCT and the alias reduction.
pub struct Mp3Filterbank { /* … */ }
impl Mp3Filterbank {
    pub fn new() -> Self;
    /// Samples needed for `alignments` consecutive alignments.
    pub fn span(alignments: usize) -> usize;
    /// Calls `each(alignment, lines)` for alignments 0..n, where `lines`
    /// covers `subbands` (18 lines each), scaled as in `Mdct`.
    pub fn analyze(&mut self, input: &[f32], subbands: Range<usize>, each: impl FnMut(usize, &[f32]));
}
```

The polyphase stage runs once at every sample; alignments share it. The 512 window coefficients are the table of the standard.

- [ ] **Step 1: Failing tests:** `a_tone_lands_on_its_line`; `white_noise_has_unit_variance_on_every_line` (±5 %); `it_undoes_an_mp3_decoder`: a committed fixture made from a 1 s synthetic noise-and-tones signal encoded at 128 kbps: at one of 576 alignments the share of near-zero lines is more than twice that of every other.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate.
- [ ] **Step 5: Commit** `feat(dsp): add the MP3 analysis filterbank`

### Task 4: Evidence and rules (`fi-model`)

**Interfaces — Produces:**

```rust
/// Parts that show something, of the parts where it could be measured.
pub struct Share { pub parts: u32, pub of: u32 }
pub struct Cutoff { pub hz: u32, pub drop_db: f32, pub share: Share, pub ranges: Vec<FrameRange> }
pub enum CodecFamily { Mp3, Aac, Vorbis }
pub struct Framing { pub family: CodecFamily, pub score: f32, pub share: Share, pub ranges: Vec<FrameRange> }
pub struct BandHoles { pub from_hz: u32, pub share: Share, pub ranges: Vec<FrameRange> }
pub struct RateWall { pub source_rate: u32, pub empty_above: bool, pub share: Share, pub ranges: Vec<FrameRange> }
pub struct EffectiveBits { pub used: u8, pub stated: u8 }

pub enum Reason { LossyFormat, TooShort, TooQuiet, RateTooLow, FloatSamples, Unreadable }
pub enum Level { NoIndications, Suspicious, AlmostCertain, NotAssessed(Reason) }
/// Which detectors passed calibration (V9).
pub struct Trust { pub cutoff: bool, pub framing: bool, pub holes: bool, pub upsampling: bool }

pub struct LossyEvidence { pub cutoff: Option<Cutoff>, pub framing: Option<Framing>, pub holes: Option<BandHoles> }
pub fn lossy_origin(evidence: &LossyEvidence, trust: &Trust) -> Level;
pub fn upsampled(wall: Option<&RateWall>, trust: &Trust) -> Level;
pub enum Headline { Damaged, AlmostCertain, Suspicious, NotAssessed, NoIndications }
pub fn headline(integrity: Integrity, lossy: Level, upsampled: Level, bits: Option<EffectiveBits>) -> Headline;
```

Framing counts as consistent when at least 4 parts and at least half of the assessed parts share one alignment; `AlmostCertain` needs that. A rate too low to be upsampled is not a gap in the analysis: `NotAssessed(RateTooLow)` and `NotAssessed(FloatSamples)` do not reach the headline.

- [ ] **Step 1: Failing tests,** one per rule: `v1_a_cutoff_alone_is_at_most_suspicious`, `v2_framing_and_other_evidence_are_almost_certain`, `v2_framing_in_few_parts_is_not_almost_certain`, `v3_framing_alone_is_suspicious`, `v4_a_wall_with_an_empty_band_is_almost_certain`, `v4_a_wall_alone_is_suspicious`, `v5_integrity_does_not_change_authenticity`, `v9_an_uncalibrated_detector_never_makes_it_almost_certain`, `v11_the_headline_is_the_most_serious_result`, `v11_unused_bits_are_suspicious`, `v11_cannot_be_verified_is_never_the_headline`. Properties: `adding_evidence_never_lowers_the_level`, `without_framing_it_is_never_almost_certain`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. V6, V7, V8 and V10 are pinned in Task 8, where ranges and reasons are produced (V10 by a `limits` list in the report).
- [ ] **Step 5: Commit** `feat(model): add the evidence and the verdict rules`

### Task 5: Codec framing (D2)

**Interfaces — Produces:**

```rust
pub struct PartFraming { pub family: CodecFamily, pub score: f32, pub alignment: u32 }
/// `None` when the part cannot be assessed.
pub fn part_framing(&mut self, start: u64, channels: &[Vec<f32>], rate: u32) -> Option<PartFraming>;
pub fn combine(parts: &[(FrameRange, Option<PartFraming>)]) -> Option<Framing>;
```

- Signals: every channel; for stereo also mid and side, divided by √2. The best score wins.
- Lines between 6 and 15.5 kHz. Statistic per alignment: the mean of `ln(|X| / σ + 1)`, where σ is the noise of rounding to 16 bits. Score: `(median − minimum) / (1.4826 · MAD)`.
- Families and alignments: MP3 (576), AAC with a KBD α = 4 and a sine window (1024), Vorbis (1024, compared modulo 128 because block switching moves it by multiples of 128).
- A part is not assessed when its median statistic is near zero (nothing but noise in the band) or its spread is zero.
- Rates above 48 kHz are not covered.

- [ ] **Step 1: Test support:** synthetic music (several decaying harmonic tones over filtered noise, seeded), and a codec simulation: MDCT, quantisation with a step per band, inverse.
- [ ] **Step 2: Failing tests:** `quantised_audio_shows_its_framing` (AAC simulation, trimmed by 777 samples: the right family and alignment in every part); `an_mp3_fixture_shows_mp3_framing`; `untouched_audio_has_no_framing` (20 seeds); `silence_has_no_framing`; `identical_channels_are_assessed`; `a_side_signal_is_enough`; `regular_signals_are_not_almost_certain` (clicks every 576 and 1024 samples, tones, a square wave: through `lossy_origin` with full trust).
- [ ] **Step 3–5:** FAIL, implement, PASS, gate.
- [ ] **Step 6: Commit** `feat(analysis): find codec framing`

### Task 6: Cutoff and band holes (D1, D3)

**Interfaces — Produces:**

```rust
pub struct PartSpectrum { pub db: Vec<f32>, pub bin_hz: f32 }          // mean of 4096-sample frames
pub fn part_cutoff(spectrum: &PartSpectrum) -> Option<PartCutoff>;      // { hz, drop_db }
pub fn combine_cutoffs(parts: &[(FrameRange, Option<PartCutoff>)]) -> Option<Cutoff>;
pub fn part_holes(&mut self, channels: &[Vec<f32>], rate: u32) -> Option<f32>;   // share of blocks with a hole
```

- A wall: the level falls by at least `WALL_DROP_DB` within 500 Hz, and nothing above it rises again. Evidence only when it is below 20.5 kHz, and its frequency stays within 300 Hz in most parts.
- A hole: a 1 kHz band above 10 kHz falls to the rounding noise for whole blocks, comes back, and the band below stays on.

- [ ] **Step 1: Failing tests:** `a_steep_low_pass_is_a_wall_at_its_frequency` (16 kHz ± 150 Hz); `a_gradual_roll_off_is_not_evidence`; `full_bandwidth_has_no_cutoff`; `an_anti_alias_filter_at_21_khz_is_not_evidence`; `a_wall_that_moves_is_not_evidence`; `switched_bands_are_holes`; `a_fade_out_has_no_holes`; `a_band_that_is_always_off_is_not_a_hole`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate.
- [ ] **Step 5: Commit** `feat(analysis): find cutoffs and band holes`

### Task 7: Upsampling and effective bits (D4, D5)

**Interfaces — Produces:**

```rust
pub fn part_wall(spectrum: &PartSpectrum, rate: u32) -> Option<PartWall>;   // { source_rate, empty_above }
pub fn combine_walls(parts: &[(FrameRange, Option<PartWall>)]) -> Option<RateWall>;
pub struct BitCounter;   // new(), add(&[Vec<i32>]), effective(stated: u8) -> Option<EffectiveBits>
```

- Source rates: 32, 44.1, 48, 88.2 and 96 kHz, when lower than the file's. The wall lies between 90 % and 101 % of the source's Nyquist frequency.
- Empty: the band above is flat within 6 dB and at the level of the noise floor.
- Digital silence throughout gives no effective bits (`None`).

- [ ] **Step 1: Failing tests:** `audio_raised_from_44_to_96_khz_has_a_wall_and_an_empty_band`; `true_high_resolution_has_no_wall`; `rising_ultrasonic_noise_is_not_upsampling`; `a_natural_roll_off_is_not_a_wall`; `padded_16_bit_audio_uses_16_of_24_bits`; `one_low_bit_anywhere_counts`; `channels_are_counted_together`; `silence_has_no_effective_bits`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate.
- [ ] **Step 5: Commit** `feat(analysis): find upsampling and unused bits`

### Task 8: One pass, one report

**Interfaces — Produces:**

```rust
pub struct Report {
    pub info: StreamInfo, pub outcome: Outcome, pub integrity: Integrity,
    pub lossy: LossyEvidence, pub lossy_origin: Level,
    pub wall: Option<RateWall>, pub upsampled: Level,
    pub bits: Option<EffectiveBits>, pub headline: Headline,
    pub limits: Vec<Limit>, pub thresholds_version: u32,
}
pub enum Limit { HighBitrateLossy, ResampledLossy, NotCoveredCodecs, HiddenPadding, RateNotCovered }
pub fn analyze(path: &Path, cancel: &AtomicBool) -> Result<Option<Report>, OpenError>;
```

- Parts: one every 10 s, or closer in short tracks so that there are at least 8; each keeps 32 768 frames. A track shorter than 5 s, or with fewer than 4 parts that can be assessed, is `NotAssessed`.
- `Report` lives in `fi-analysis`, since `Outcome` belongs to `fi-decode`.

- [ ] **Step 1: Failing tests:** `a_clean_file_has_no_indications_and_says_its_limits` (V10); `a_coded_file_is_suspicious_with_its_ranges` (V6); `a_track_coded_in_its_second_half_says_which_part` (V6); `v7_a_lossy_file_is_not_assessed`; `v8_a_short_or_silent_track_is_not_assessed`; `a_damaged_file_is_still_assessed` (V5); `a_cancelled_analysis_returns_none`; `an_unknown_length_is_analysed`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate.
- [ ] **Step 5: Example** `report`: one line per file, and the evidence below it. Run it on local audio: record in the ledger only counts and time. Target: a 12-track CD in under 60 s with three threads.
- [ ] **Step 6: Documentation:** `docs/technical/analysis.md`, and `README.md`, `CLAUDE.md`, `architecture.md`, `testing.md` in line with the code.
- [ ] **Step 7: Commit** `feat(analysis): analyse a file in one pass`, then review and merge as in plan 1.

---

## Left for later plans

- Final thresholds and `Trust`: plan 3. Until then nothing is `AlmostCertain`.
- Spectrogram data: plan 5, where it is drawn. The job pool: plan 4, its first user.
