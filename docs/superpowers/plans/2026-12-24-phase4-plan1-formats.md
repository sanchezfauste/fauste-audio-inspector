# More Formats and DSD: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** examine WavPack, Monkey's Audio, Opus and DSD files with the same detectors.

**Architecture:** `fi_decode::Decoder` chooses by signature between the symphonia reader there is and a `Frames` source for the new formats. Everything after it stays as it is; `Codec` gains `WavPack`, `MonkeysAudio`, `Opus` and `Dsd { rate }`.

**Tech Stack:** `wavicle` 0.2, `ape-decoder` 0.3, a pure Rust Opus decoder.

**Spec:** `docs/superpowers/specs/2026-12-24-phase4-formats-and-library-design.md`

## Global Constraints

- Every channel and sample as stored; nothing repaired in silence; no panic on bad data.
- Fixtures are synthetic. DSD is made by the tests.

## Review Focus

1. Cut files, a damaged block in the middle, and garbage after a good signature, in each format.
2. Headers that lie about sizes, channels, rates or lengths: no huge allocation, no endless loop.
3. DSD of 64 to 512 and the 48 kHz family; one and six channels; the last block of a DSF, which is padded.
4. Float and 32-bit WavPack, 8-bit Monkey's Audio.
5. Statements about DSD that a genuine SACD would contradict.

### Task 1: WavPack and Monkey's Audio

**Files:** `crates/fi-decode/src/{lib,frames,wavpack,ape,symph}.rs`; tests `crates/fi-decode/tests/it/{wavpack,ape}.rs`.

**Produces:** `trait Frames { fn info(&self) -> &StreamInfo; fn next(&mut self, out: &mut Samples) -> Option<Piece>; }`, `Piece::{Audio { frames }, Lost { frames }, End { whole: bool }}`.

- [ ] Failing tests: exact samples of 16, 24 and 32 bits and float; `a_damaged_block_is_a_gap_where_it_is`; `a_cut_file_is_truncated`; `all_sums_right_is_intact`.
- [ ] Implement, pass, commit `feat(decode): read WavPack and Monkey's Audio`.

### Task 2: Opus

- [ ] Failing tests: a tone keeps its level and pitch; length is the one declared; a cut file is incomplete.
- [ ] Implement, pass, compare with ffmpeg, commit `feat(decode): read Opus`.

### Task 3: DSD

**Files:** `crates/fi-dsp/src/dsd.rs` (`Decimator::new(dsd_rate)`, `rate()`, `push(&[u8], &mut Vec<f32>)`), `crates/fi-decode/src/dsd.rs`.

- [ ] Failing tests: response of the filter (±0.1 dB to 36 kHz, −100 dB where it aliases); a tone made with a modulator comes out at its level, in DSF and DSDIFF; the padding of the last block is not audio; a cut file is truncated.
- [ ] Implement, pass, commit `feat(decode): read DSD`.

### Task 4: Results, texts and documents

- [ ] Failing tests: `v_dsd_from_pcm_is_never_more_than_suspicious`; a DSD made from 44.1 kHz audio has a wall, one made from wide audio has none; texts in both languages.
- [ ] Run it over the local DSD files: how many have a wall, and look at them.
- [ ] Documents, gate, review, pull request.
