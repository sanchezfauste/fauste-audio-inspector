# Mastering: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** measure how a track was mastered and say it in plain words, in the command and the window.

**Architecture:** `fi_analysis::MasteringMeter` takes every block of the pass and gives a `fi_model::Mastering`; its rules are pure functions there; `fi-text` words them; the window draws the two graphs from the report alone.

**Tech Stack:** Rust, `ebur128` 0.1 (MIT), `realfft` through `fi-dsp`.

**Spec:** `docs/superpowers/specs/2026-12-24-phase3-mastering-design.md`

## Global Constraints

- Loudness ±0.1 LU, LRA ±1 LU, true peak +0.2/−0.4 dB on the EBU signals; DR equal to published reports.
- No score, no "better", no change of headline or exit code.
- No audio is committed; the EBU signals are made by the tests.

## Review Focus

1. Mono, more than two channels, and rates from 8 to 384 kHz.
2. Silent tracks, tracks shorter than a block, silence at both ends.
3. Floating-point files above full scale, with NaN and infinities.
4. A quiet track with flat tops that are not clipping: square waves, synthesisers.
5. Gaps in damaged files: times stay right, and a gap makes no step.

### Task 1: Loudness, peaks and DR

**Files:** create `crates/fi-model/src/mastering.rs`, `crates/fi-analysis/src/mastering.rs`; tests in both crates.

**Produces:** `Mastering { loudness: Option<Loudness { integrated, range, short: Peak }>, true_peak: Option<Peak>, sample_peak_db, dr: Option<f32>, clipping: Marks, clipped_longest: u32, correlation: Option<f32>, balance_db: Option<f32>, identical: bool, silent: Vec<bool>, dc: Vec<f32>, quietest_db: Option<f32>, spectrum: Vec<Band { hz, db }>, curve: Vec<Option<f32>> }`, `Peak { value: f32, at: u64 }`; `MasteringMeter::new(&StreamInfo)`, `add(start, &Samples)`, `finish() -> Mastering`.

- [ ] Failing tests `ebu_3341_…`, `ebu_3342_…` for the signals of the spec; `dr_of_a_known_signal` against the definition written out in the test; `a_float_file_above_full_scale`; `silence_has_no_loudness`.
- [ ] Implement, pass, compare DR with the local reports, commit `feat(analysis): measure loudness, peaks and dynamics`.

### Task 2: Clipping, channels, noise and spectrum

- [ ] Failing tests: `flat_tops_are_clipping`, `a_quiet_square_wave_is_not_clipping`, `opposite_channels`, `mono_in_two_channels`, `a_quieter_channel`, `dc_offset`, `noise_floor_skips_digital_silence`, `the_spectrum_of_white_noise_rises_3_db_per_octave_by_thirds`, `a_tone_is_in_its_band`.
- [ ] Implement, pass, commit `feat(analysis): measure clipping, channels and spectrum`.

### Task 3: Rules, texts, command line and album

- [ ] Failing tests `m1_…` to `m8_…`; texts in both languages; `why_says_how_it_was_mastered`; `the_dr_of_an_album`.
- [ ] Implement, pass, commit `feat(cli): say how a track was mastered`.

### Task 4: Window and documents

- [ ] Failing tests: `the_mastering_part_is_shown`, `the_picture_can_be_changed` (each picture says in words what it shows).
- [ ] Implement; screenshot; user guide, README, technical docs; gate, review, pull request.
