# Damage in the Sound, and Albums in the Window: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** find damage that a checksum cannot show, and show it and the album results in the window. It joins plans 2 and 3 of the spec, because the second only shows what the first finds.

**Architecture:** `fi_analysis::DamageDetector` runs in the same pass as the other detectors; `fi_model::Damage` holds the rules; `fi-text` words both; `fi_app::session` looks at a folder in a thread once its last track is done.

**Spec:** `docs/superpowers/specs/2026-12-24-phase2-integrity-and-albums-design.md`, §4 to §6.

## Global Constraints

- At most 1 original in 100 with a finding of D6 to D8, each examined.
- No finding changes the headline or the exit code.
- The window never waits.

## Review Focus

1. Electronic music with digital silence, or cut on purpose: a habit, not damage.
2. Live and gapless albums: no cut at the end when the next track goes on.
3. A track removed, cancelled or added again while its album is looked at.
4. Very short tracks, mono and more than two channels.
5. High sample rates: durations in time, not in samples.

### Task 1: Detectors and rules

- [x] Tests `d6_…` to `d9_…` in `fi-model` and `fi-analysis`, blocks of any size, gaps, short tracks; then `damage.rs` in both.

### Task 2: Calibration

- [x] `fi-calibration damage <manifest> tuning|held-out`: findings in originals, and damage put in known places. Choose thresholds on the tuning set, judge once on the other, publish both.

### Task 3: Report, texts and command line

- [x] `Report::damage`, `Explanation::listen`, `Album::cut_at_end`; tests `places_worth_a_listen_do_not_change_the_result`, `d9_a_track_cut_at_the_end_is_named_unless_the_next_goes_on`, `damage_in_the_sound_is_worth_a_listen_and_no_error`.

### Task 4: Window

- [x] `Session::album(&Path)`; the folder row says its result, and each track has "Worth a listen" and "Its album". Tests `an_album_is_looked_at_when_all_its_tracks_are_done`, `part_of_a_folder_is_no_album`, `an_album_and_what_is_worth_a_listen_are_shown`.
