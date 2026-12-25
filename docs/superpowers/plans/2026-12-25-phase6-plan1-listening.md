# Phase 6, plan 1: The listening test and the simulator — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** a blind test that tells a person whether they hear the difference between a track and its MP3, or between two tracks.

**Architecture:** the crate `fi-listen` prepares two passages that differ only in their sound, runs the test as a pure state machine and plays them. The window has one more dialog, `ui/listen.rs`.

**Tech Stack:** `mp3lame-encoder` (LAME, LGPL-3.0, compiled with the program), `cpal`, `rubato`, `getrandom`.

**Spec:** `docs/superpowers/specs/2026-12-25-phase6-listening-design.md`

## Global Constraints

- Passage of 20 s; bitrates 96, 128, 192, 256 and 320; 16 rounds; limits of 1 % and 5 %; 10 ms of silence at each change; correlation of at least 0.5; up to 2 s apart.
- Nothing shows how the test goes before its end.
- The callback of the device neither allocates nor locks.
- Every message in the eleven languages.
- Originals are only read. The MP3 lives in a temporary file that is deleted.

## Review Focus

- An answer that leaks: a different length, level, wait or accessible name when X is B.
- The device disappears, or refuses the rate, in the middle of a test.
- A passage of silence, or one shorter than a second.
- The track is removed or analysed again while its dialog is open.
- Two editions with another speed or another start.

---

### Task 1: `trial` and `mix`

**Interfaces:** `Trial::new(rounds, draw: impl FnMut() -> bool)`, `x() -> Side`, `answer(Side)`, `round() -> (usize, usize)`, `result() -> Option<Score>`; `Score { right, rounds }`, `chance() -> f64`. `Mix::new(Arc<Pair>, Arc<Control>)`, `fill(&mut [f32], channels)`; `Control::{play(Side), stop(), set_volume(f32), share()}`.

- [ ] `chance_is_that_of_a_coin`, `nothing_is_told_before_the_end`, `a_change_goes_through_silence`, `the_passage_starts_again`; seen failing; implemented.
- [ ] `feat(listen): run a blind test`

### Task 2: `passage`, `pair`, `simulate`

**Interfaces:** `Passage::read(path, start, cancel) -> Result<Option<Passage>, ListenError>`, `resampled(rate)`; `Pair::{of_editions(a, b), of_copy(a, b)}`; `simulate(&Passage, kbps) -> Result<Passage, ListenError>`.

- [ ] `an_mp3_comes_back_in_its_place`, `the_detectors_notice_the_simulated_mp3`, `editions_are_lined_up_and_levelled`, `other_recordings_are_refused`, `neither_goes_over_full_scale`; seen failing; implemented.
- [ ] `feat(listen): prepare two passages that differ only in their sound`

### Task 3: `output`

**Interfaces:** `Output::open(rate) -> Result<Output, ListenError>`, `rate()`, `play(Arc<Pair>) -> Arc<Control>`; a trait `Sink` so that the tests of the window need no device.

- [ ] The thread, the formats of the device, the errors.
- [ ] CI, release build and packages know ALSA.
- [ ] `feat(listen): play through the device of the system`

### Task 4: The window

- [ ] `ui/listen.rs`; messages in the eleven languages; tests: the dialog prepares, plays, asks 16 times, says the count; X says nothing of what it is; without a device it says so.
- [ ] `feat(app): compare two tracks by ear`

### Task 5: Documents

- [ ] README, guides (en, es), `CLAUDE.md`, main spec, website, `docs/technical/`.
- [ ] `docs: explain the listening test`
