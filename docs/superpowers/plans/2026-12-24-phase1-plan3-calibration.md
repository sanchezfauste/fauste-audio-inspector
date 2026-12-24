# Phase 1 · Plan 3 — Calibration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Measure every detector on recordings of proven origin and on lossy and false high-resolution versions of them, set the thresholds from one half of the albums, judge them on the other half, and publish the figures.

**Architecture:** `fi-calibration` is a developer tool that is never shipped. It reads a private manifest, makes each variant in a temporary folder with `ffmpeg`, analyses it with `fi-analysis`, and appends one line of raw measurements to a results file. A second command turns results into tables with intervals. The repository gets only the aggregate figures.

**Tech Stack:** Rust 1.98.1, rayon 1.12.0, tempfile; `ffmpeg` with libmp3lame, its AAC encoder, libopus and libvorbis, installed locally.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`, §4.2 (V9), §4.3, §5, §6.

**Position in Phase 1:** plan 3 of 5, on `fi_analysis::analyze` and `Report` from plan 2.

## What is available, and what it cannot show

130 `verified` tracks from 10 albums, released between 1994 and 2018, all of one genre. There is no classical, jazz, acoustic, electronic or pre-1980 music among them. This plan can therefore show that a detector works on this material, and reject one that does not. It cannot show that a detector is safe on all music. Spec §6.1 asks for that variety before the first public release, and that gate stays closed at the end of this plan.

## Global Constraints

Those of plans 1 and 2, and:

- Nothing that identifies a track enters the repository: no names, paths, or hashes of audio. Results name albums only by a number.
- The manifest and the raw results live in `test-data/`, which is git-ignored.
- Thresholds are chosen on the tuning albums only. The held-out albums are analysed once with the final table; if anything changes afterwards, the document says so.
- Variants are made in a temporary folder and deleted after use. Originals are only read.
- CI needs neither `ffmpeg` nor reference audio.
- Branch `feat/phase1-calibration`.

## Review Focus

1. **Tuning on the held-out set by accident.** Expect: `run` refuses the held-out set unless it is named, and the results carry the set and the thresholds version. Task 2.
2. **A variant that failed to encode counted as "not detected".** Expect: an error line, counted apart. Task 2.
3. **An interval that treats tracks of one album as independent.** Expect: resampling by album. Task 3 (`tracks_of_one_album_do_not_narrow_the_interval`).
4. **Few albums giving a falsely narrow interval at 0 %.** Expect: when nothing was found, the upper limit comes from the number of albums, not of tracks. Task 3 (`zero_of_many_tracks_still_has_an_upper_limit`).
5. **A private name leaking into the published tables.** Expect: `summary` has no access to paths; the results file does not hold them. Task 2.

---

### Task 1: Raw measurements in the report

**Files:** `crates/fi-analysis/src/{analyze,lib}.rs`, tests.

**Produces:** `Report::parts: Vec<PartFindings>`, with `pub struct PartFindings { pub range: FrameRange, pub framing: Option<PartFraming>, pub cutoff: Option<PartCutoff>, pub wall: Option<PartWall>, pub holes: Option<PartHoles> }`. Plan 5 also shows them under "All figures".

- [ ] **Step 1: Failing test** `the_report_keeps_what_each_part_showed`: as many entries as parts, in order, and the framing share equals a count over them.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. **Step 5: Commit** `feat(analysis): keep the figures of each part`

### Task 2: Variants and runs (`fi-calibration`)

**Produces:** the binary `fi-calibration` with

```text
fi-calibration run <manifest> <results> --set tuning|held-out [--every N] [--jobs N]
```

- Manifest: tab-separated `album number, class, path`. Albums are split by number: even ones tune, odd ones are held out.
- `pub enum Variant` with the list of spec §6.2 and `fn arguments(&self) -> Vec<&str>` for `ffmpeg`. Originals are analysed whole; variants from a stretch of 60 s in the middle, which has as many parts as a whole short track.
- Disguises (trim of 777 samples, gain −2 dB with dither) are applied to MP3 at 192 and 320 kbps and AAC at 256 kbps.
- Results: one line per analysis with set, class, album number, track number within the album, variant, thresholds version, headline and each level, the evidence with its share, and the scores of the parts.
- A run that finds its line already written skips it, so that an interrupted run goes on.

- [ ] **Step 1: Failing tests:** `every_variant_of_the_spec_is_listed`; `albums_never_share_sets`; `the_held_out_set_must_be_named`; `results_hold_no_path`; `a_failed_encoder_is_an_error_line`; `an_interrupted_run_goes_on` (with a stand-in for the encoder).
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. **Step 5: Commit** `feat(calibration): analyse variants of reference recordings`

### Task 3: Tables with honest intervals

**Produces:** `fi-calibration summary <results>`: Markdown tables per class, set and variant: tracks, albums, share at each level, and a 95 % interval.

- Interval: percentile bootstrap over albums, 10 000 draws, fixed seed. When all albums agree on 0 % or 100 %, the exact one-sided limit for that number of albums, `1 − 0.05^(1/albums)`.

- [ ] **Step 1: Failing tests:** `a_share_matches_a_count_by_hand`; `tracks_of_one_album_do_not_narrow_the_interval`; `zero_of_many_tracks_still_has_an_upper_limit` (5 albums → 45 %); `errors_are_counted_apart`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. **Step 5: Commit** `feat(calibration): summarise results by album`

### Task 4: Tune, then judge

- [ ] **Step 1:** Run the tuning set. Look at the distribution of each measurement for originals and variants, and choose each threshold with a margin on the side of the originals. Record the reason for each in the ledger.
- [ ] **Step 2:** Fix the table: `THRESHOLDS_VERSION = 1`. Run the tuning set again and check it.
- [ ] **Step 3:** Run the held-out set once.
- [ ] **Step 4:** Apply spec §6.3. Set each `Trust` field only if the held-out originals show no false `AlmostCertain`, evaluated with full trust. A detector that misses its target is limited or removed, never adjusted to the held-out set. Every flagged original is examined by hand and described without naming it.
- [ ] **Step 5:** Record the scores of the synthetic signals of `fi-analysis` in a test, `calibrated_detectors_keep_their_margins`, which runs in CI (spec §10).

### Task 5: Publish

- [ ] **Step 1:** `docs/technical/calibration.md`: method, material and its limits in the first paragraph, encoder versions and options, the thresholds with their reasons, the tables, the flagged originals, what is not covered, and how to repeat it with one's own recordings.
- [ ] **Step 2:** A constant table in `fi-model` with the counts the application shows (spec §4.3): for each result, how many genuine tracks and albums gave it. A test compares it with the document.
- [ ] **Step 3:** Bring `README.md`, `CLAUDE.md`, `analysis.md`, `architecture.md` and `testing.md` into line. The release gate of §6.1 is stated in the README's roadmap.
- [ ] **Step 4: Commit** `feat(analysis): calibrate the detectors`, then review and merge as in plan 1.
