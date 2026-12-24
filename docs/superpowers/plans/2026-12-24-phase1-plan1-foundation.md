# Phase 1 · Plan 1 — Foundation and Exact Decoding Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stand up the workspace, repository files and CI, and decode every Phase 1 format without altering or hiding anything, so that a file can be reported as intact, damaged or impossible to verify.

**Architecture:** `fi-model` holds the domain types and the integrity rule, with no I/O. `fi-decode` wraps symphonia: it streams all channels as original samples, asks for the FLAC MD5 check, and turns every anomaly into a `DecodeFault` with its position. An example program prints the result for real files; the real command line comes in plan 4.

**Tech Stack:** Rust 1.98.1 (edition 2024), symphonia 0.6.1, thiserror 2.0.21, tracing 0.1.44; dev: tempfile 3.27.0, proptest 1.11.0, md-5 0.11.0; GitHub Actions, cargo-deny, cargo-fuzz.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`. Read §1.1–1.3, §3, §4.1, §5.1, §5.2, §9 and §11 before starting.

**Position in Phase 1:** plan 1 of 5. Each later plan is written after the previous one lands, against its real interfaces.

| Plan | Scope |
|---|---|
| **1** | Foundation and exact decoding (this document) |
| 2 | `fi-dsp`, detectors D1–D5, verdict rules V1–V11 |
| 3 | `fi-calibration`, thresholds, published results |
| 4 | `fi-text`, `fi-cli` |
| 5 | `fi-app`, release-please, release archives |

## Global Constraints

- All code, identifiers, comments, docs and commit messages in **English**.
- Never name other audio analysis or inspection applications. Codecs, formats, calibration encoders, AccurateRip and CTDB are allowed (spec §1.2).
- Toolchain pinned to `1.98.1`, edition `2024`, resolver `3`, `rust-version = "1.98"`, `license = "GPL-3.0-or-later"`, `publish = false`, version `0.1.0`.
- `unsafe_code = "forbid"`; clippy `unwrap_used`, `expect_used` and `panic` denied outside tests; `fi-decode` has `#![deny(clippy::indexing_slicing)]`.
- Files are opened read-only. No network access.
- One integration-test binary per crate: `tests/it/main.rs` with a `mod` line per file.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass before every commit.
- Work on `feat/phase1-foundation`, from an up-to-date `master`; it reaches `master` by pull request. Commits end with the attribution trailer the harness provides.
- No file name, tag or path of anyone's music collection in the repository.

## Review Focus

1. **A FLAC whose damaged frame is skipped by the reader.** Expect: `Damaged` with the position of the missing part, not a shorter track that looks fine. Pinned in Task 5 (`a_damaged_frame_is_a_gap_at_its_position`).
2. **An interrupted download.** Expect: everything up to the cut is decoded, then `Truncated`. Pinned in Task 5 (`a_truncated_file_*`).
3. **A FLAC encoded without an MD5.** Expect: `CannotBeVerified`, never `Intact`. Pinned in Task 4 (`a_missing_md5_is_absent`).
4. **A badly corrupted file producing endless faults.** Expect: bounded memory and a count of what was left out. Pinned in Task 5 (`faults_are_capped_and_counted`).
5. **A file with the wrong extension, no audio, or zero bytes.** Expect: a named error, or decoding by content; no panic. Pinned in Task 6 (`the_content_decides_not_the_extension`, `not_audio_is_unsupported`).

---

## File Structure

```
Cargo.toml  Cargo.lock  rust-toolchain.toml  clippy.toml  deny.toml
README.md  CLAUDE.md  AGENTS.md  CONTRIBUTING.md  SECURITY.md  NOTICE
sonar-project.properties
.claude/settings.json  .claude/hooks/*.sh  .claude/agents/docs-sync-checker.md
.github/workflows/{ci,commits,fuzz}.yml
.github/dependabot.yml  .github/pull_request_template.md  .github/ISSUE_TEMPLATE/*.yml
scripts/check-commits.sh
crates/fi-model/src/
  lib.rs            module list and re-exports
  stream.rs         Codec, SampleFormat, StreamInfo, FrameRange
  integrity.rs      Checksum, DecodeFault, Integrity, assess
crates/fi-decode/src/
  lib.rs            Decoder, Block, Samples, Outcome, OpenError
  samples.rs        symphonia buffers to exact samples
  faults.rs         FaultLog: positions, cap, counts
  check.rs          check_file: decode a whole file for its integrity
crates/fi-decode/examples/integrity.rs
crates/fi-decode/tests/it/{main,pcm,flac,faults,formats,read_only}.rs
crates/fi-decode/tests/it/support/{mod,wav,flac}.rs   file writers
crates/fi-decode/tests/fixtures/                      small synthetic files + README
fuzz/                                                 cargo-fuzz target `decode`
docs/technical/{README,architecture,decoding,testing}.md
```

---

### Task 1: Workspace and `fi-model`

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`
- Create: `crates/fi-model/Cargo.toml`, `src/lib.rs`, `src/stream.rs`, `src/integrity.rs`
- Test: `crates/fi-model/tests/it/main.rs`, `crates/fi-model/tests/it/integrity.rs`

**Interfaces:**
- Produces (all `Debug + Clone + PartialEq`):

```rust
pub enum Codec { Flac, Alac, Pcm, Mp3, Aac, Vorbis, Other(String) }
impl Codec { pub fn is_lossless(&self) -> Option<bool> }   // None for Other
pub enum SampleFormat { Int { bits: u8 }, Float }
/// Frames, `end` exclusive.
pub struct FrameRange { pub start: u64, pub end: u64 }
impl FrameRange { pub fn seconds(&self, sample_rate: u32) -> Option<(f64, f64)> } // None at rate 0
pub struct StreamInfo {
    pub codec: Codec, pub sample_rate: u32, pub channels: u16,
    pub format: Option<SampleFormat>,      // None for lossy codecs
    pub declared_frames: Option<u64>,      // only when the file stores it
}
pub enum Checksum { Match, Mismatch, Absent }
pub enum DecodeFault {
    Gap(FrameRange),
    CorruptPacket { at: u64 },
    Truncated { expected: u64, decoded: u64 },
    NonFinite { first_at: u64, count: u64 },
}
pub enum Integrity { Intact, Damaged, CannotBeVerified }
pub fn assess(checksum: &Checksum, faults: &[DecodeFault]) -> Integrity
```

- [ ] **Step 1: Create the workspace files.** Take `rust-toolchain.toml` and `clippy.toml` from Fauste Player unchanged. `Cargo.toml` takes its lints and profiles, `members = ["crates/*"]`, `exclude = ["fuzz"]`, and only the dependencies in the Tech Stack line. `symphonia` uses `default-features = false` with the features for FLAC, ALAC, WAV, AIFF, CAF, MP3, AAC, ISO MP4, Vorbis, Ogg, PCM and all metadata. `deny.toml` takes its policy with an empty `ignore` list and no exceptions.

- [ ] **Step 2: Write the failing tests** in `tests/it/integrity.rs`

```rust
#[test]
fn a_match_without_faults_is_intact() {
    assert_eq!(assess(&Checksum::Match, &[]), Integrity::Intact);
}
#[test]
fn a_mismatch_is_damaged() {
    assert_eq!(assess(&Checksum::Mismatch, &[]), Integrity::Damaged);
}
#[test]
fn any_fault_is_damaged_whatever_the_checksum() {
    let fault = [DecodeFault::CorruptPacket { at: 10 }];
    for c in [Checksum::Match, Checksum::Mismatch, Checksum::Absent] {
        assert_eq!(assess(&c, &fault), Integrity::Damaged);
    }
}
#[test]
fn no_checksum_and_no_fault_cannot_be_verified() {
    assert_eq!(assess(&Checksum::Absent, &[]), Integrity::CannotBeVerified);
}
#[test]
fn a_range_converts_to_seconds() {
    let r = FrameRange { start: 44_100, end: 66_150 };
    assert_eq!(r.seconds(44_100), Some((1.0, 1.5)));
    assert_eq!(r.seconds(0), None);
}
```

- [ ] **Step 3: Run them.** `cargo test -p fi-model` → FAIL: unresolved names.
- [ ] **Step 4: Implement** the types and `assess` with the signatures above.
- [ ] **Step 5: Run the whole gate.** fmt, clippy and `cargo test --workspace` pass; `cargo deny check` reports no error.
- [ ] **Step 6: Commit** `feat(model): add the workspace and the integrity rule`

---

### Task 2: Repository files and CI

**Files:** Create every root document, `.claude/`, `.github/` and `scripts/` file in the structure above, `sonar-project.properties`, and `docs/technical/{README,architecture}.md`. `fuzz.yml` and the other technical documents belong to Task 7.

**Interfaces:**
- Produces: check names `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)`, `deny`, `title`, `commits`, required by the ruleset in Task 7.

- [ ] **Step 1: Adapt the agent and contributor files** from Fauste Player.
  - `CLAUDE.md` keeps the sections Non-negotiable rules, Commands, Workflow and skills, Pull requests, Documentation, Commits and releases, Where things are and Testing notes. The rules are those of spec §1.1, §1.2, §3.5 and §9, plus: verdict rules live in `fi-model`; detector thresholds are not configuration (spec §5); reference audio is never committed. No real-time rule.
  - Commit scopes are `model`, `decode`, `dsp`, `analysis`, `text`, `cli`, `app`, `calibration`, `deps`, `ci`, `docs`.
  - `AGENTS.md` is a pointer to `CLAUDE.md`. `NOTICE` carries the section 7(b) term as "Fauste Audio Inspector by Marc Sánchez Fauste" with `https://github.com/sanchezfauste/fauste-audio-inspector`.
  - `SECURITY.md` states: no network, originals read-only, audio and tags are untrusted input.

- [ ] **Step 2: Write `README.md`** in the siblings' section order, with only what exists: header, badges (CI, coverage, licence, platforms), one-paragraph description, AI notice, status ("in development, nothing to install yet"), Build from source, Develop, How it is built, Roadmap (spec §12), Documentation, Sibling projects (links to Fauste Player and Fauste Keys), Working with AI agents, Contributing, Security, Disclaimer, Licence. No screenshot yet. The disclaimer says that a result is evidence, not proof, and is no basis on its own to accuse a seller or delete a file.

- [ ] **Step 3: Adapt the hooks.** `rustfmt-on-edit.sh` unchanged; `guard-protected-files.sh` keeps only the release-please files; `guard-confidential-names.sh` reads `$FAUSTE_INSPECTOR_FORBIDDEN_NAMES`, else `~/.config/fauste-audio-inspector/forbidden-names.txt`. `docs-sync-checker.md` drops the site, Android and store lines.

- [ ] **Step 4: Adapt the workflows.**
  - `ci.yml`: jobs `changes`, `test` (fmt, clippy, tests under `cargo llvm-cov` on the three systems), `sonarqube` (skipped without `SONAR_TOKEN`), `deny` and `fuzz-build` (`cargo +nightly check --manifest-path fuzz/Cargo.toml --bins`, added in Task 7 with the target). No Linux system packages are needed yet, so `apt-install` arrives with plan 5 and is **not** copied now.
  - `commits.yml` and `scripts/check-commits.sh` unchanged. `dependabot.yml` with the `cargo-patch` group and GitHub Actions only.
  - PR and issue templates without the site, screenshot and audio-device items; the bug form warns that logs contain file paths.

- [ ] **Step 5: Write `docs/technical/README.md`** (index) and `architecture.md` (crates that exist, and those planned, marked as such).

- [ ] **Step 6: Verify.**
  - `bash -n` on every script and hook passes.
  - `echo '{"tool_input":{"file_path":"CHANGELOG.md"}}' | CLAUDE_PROJECT_DIR=$PWD .claude/hooks/guard-protected-files.sh; echo $?` prints the refusal and `2`.
  - Every relative link in the Markdown files resolves to a file.

- [ ] **Step 7: Commit** in two: `docs: add the project documents and the agent guide`, `ci: run the checks of the sibling projects`

---

### Task 3: Exact PCM samples

**Files:**
- Create: `crates/fi-decode/Cargo.toml`, `src/lib.rs`, `src/samples.rs`
- Test: `crates/fi-decode/tests/it/{main,pcm}.rs`, `support/{mod,wav}.rs`

**Interfaces:**
- Consumes: `fi_model::{Codec, SampleFormat, StreamInfo, Checksum, DecodeFault}`
- Produces:

```rust
pub enum Samples {
    /// One vector per channel, in file order. Left-justified: full scale is
    /// the full `i32` range at every bit depth, so nothing is lost.
    Int(Vec<Vec<i32>>),
    Float(Vec<Vec<f32>>),
}
pub struct Block<'a> { pub start: u64, pub frames: usize, pub samples: &'a Samples }
pub struct Outcome {
    pub checksum: Checksum, pub decoded_frames: u64,
    pub faults: Vec<DecodeFault>, pub faults_omitted: u64,
}
#[derive(thiserror::Error)]
pub enum OpenError { Io(std::io::Error), Unsupported, NoAudio, Malformed(String) }
impl Decoder {
    pub fn open(path: &Path) -> Result<Self, OpenError>;
    pub fn info(&self) -> &StreamInfo;
    pub fn next_block(&mut self) -> Option<Block<'_>>;   // None at the end
    pub fn finish(self) -> Outcome;                       // Absent checksum if not read to the end
}
```

`next_block` returns no error: once a file is open, whatever goes wrong becomes a fault and decoding goes on or ends.

- [ ] **Step 1: Write the WAV writer** in `support/wav.rs`: `pub fn wav_int(path: &Path, rate: u32, bits: u16, channels: &[Vec<i32>])` (right-justified input, 16 and 24 bits, `WAVE_FORMAT_EXTENSIBLE` above two channels) and `pub fn wav_f32(path: &Path, rate: u32, channels: &[Vec<f32>])`.

- [ ] **Step 2: Write the failing tests** in `pcm.rs`, with a helper `decode_all(path) -> (StreamInfo, Samples, Outcome)` in `support/mod.rs` that also asserts that block starts are contiguous.
  - `sixteen_bit_samples_are_exact`: `[0, 1, -1, 32767, -32768]` stereo → each decoded value equals `v << 16`; `format == Some(SampleFormat::Int { bits: 16 })`.
  - `twenty_four_bit_samples_are_exact`: `[1, -1, 8_388_607, -8_388_608]` → `v << 8`; bits 24.
  - `float_samples_keep_values_over_full_scale`: `[0.5, 1.5, -2.0]` unchanged; `format == Some(SampleFormat::Float)`.
  - `six_channels_stay_six_in_file_order`: channel `n` holds the constant `n + 1`; `channels == 6` and the order is kept.
  - `mono_stays_mono`: `channels == 1`.

- [ ] **Step 3: Run them.** `cargo test -p fi-decode --test it pcm::` → FAIL: `Decoder` not found.
- [ ] **Step 4: Implement** `samples.rs` (`fn exact(buf: &GenericAudioBufferRef<'_>, out: &mut Samples)`: integers are shifted up to `i32`, unsigned ones re-centred first, `f64` narrowed to `f32`) and `Decoder`. Open with `AudioDecoderOptions::default().verify(true)`; probe by content with the extension as a hint.
- [ ] **Step 5: Run the tests** → PASS, then the gate.
- [ ] **Step 6: Commit** `feat(decode): decode PCM without altering the samples`

---

### Task 4: FLAC and its checksum

**Files:**
- Modify: `crates/fi-decode/src/lib.rs`
- Test: `tests/it/flac.rs`, `tests/it/support/flac.rs`, `tests/fixtures/flac/{tone16,tone24}.flac`, `tests/fixtures/README.md`

**Interfaces:**
- Consumes: Task 3's `Decoder`, `Outcome`, `decode_all`
- Produces (test support, used by Task 5):

```rust
pub enum Md5 { Correct, Wrong, Zero }
pub struct FlacFile { pub bytes: Vec<u8>, pub frame_offsets: Vec<usize>, pub block: usize }
/// Fixed-size blocks of verbatim subframes, valid CRC-8 and CRC-16.
/// `samples` are right-justified, one vector per channel.
pub fn flac(rate: u32, bits: u8, samples: &[Vec<i32>], md5: Md5) -> FlacFile
```

The writer exists so tests can damage a known frame. The MD5 covers interleaved little-endian samples, each rounded up to whole bytes.

- [ ] **Step 1: Write the writer and make the fixtures.** The fixtures are 0.5 s of a synthetic two-tone signal encoded by the reference `flac` tool, so that real prediction and Rice coding are covered. `tests/fixtures/README.md` records the exact commands and the tool's version.

- [ ] **Step 2: Write the failing tests** in `flac.rs`
  - `written_samples_come_back_exact`: 16 and 24 bits, 3 blocks of 4096 frames of proptest-generated samples; values equal after justification.
  - `a_correct_md5_matches`: `checksum == Match`, `faults` empty, `assess(..) == Intact`.
  - `a_wrong_md5_is_a_mismatch`: `Mismatch`, `faults` empty, `assess(..) == Damaged`.
  - `a_missing_md5_is_absent`: `Md5::Zero` → `Absent`, `CannotBeVerified`.
  - `reference_encoder_files_are_intact`: both fixtures → `Match`, 22 050 frames.
  - `stopping_early_is_not_a_verification`: one `next_block`, then `finish` → `Absent`.

- [ ] **Step 3: Run them.** `cargo test -p fi-decode --test it flac::` → the checksum tests FAIL.
- [ ] **Step 4: Implement** the checksum in `finish`: at the end of the stream, `finalize().verify_ok` maps `Some(true)` to `Match`, `Some(false)` to `Mismatch`, `None` to `Absent`.
- [ ] **Step 5: Run the tests** → PASS, then the gate.
- [ ] **Step 6: Commit** `feat(decode): verify the MD5 of FLAC files`

---

### Task 5: Damage with its position

**Files:**
- Create: `crates/fi-decode/src/faults.rs`
- Modify: `crates/fi-decode/src/lib.rs`
- Test: `tests/it/faults.rs`

**Interfaces:**
- Produces: `pub const MAX_FAULTS: usize = 1000;` and

```rust
pub(crate) struct FaultLog { /* … */ }
impl FaultLog {
    pub fn push(&mut self, fault: DecodeFault);          // counts beyond MAX_FAULTS
    pub fn into_parts(self) -> (Vec<DecodeFault>, u64);
}
```

symphonia's FLAC reader checks each frame's CRC and **drops** a bad frame without an error; the next packet's timestamp then jumps. That jump is the only sign of where the damage is.

- [ ] **Step 1: Write the failing tests.** FLAC cases use 10 blocks of 4096 frames.
  - `a_damaged_frame_is_a_gap_at_its_position`: flip one byte in the middle of frame 4 → faults `[Gap(FrameRange { start: 16_384, end: 20_480 })]`, `Mismatch`, and block starts after the gap keep their true position.
  - `a_damaged_first_frame_is_a_gap_from_zero`: frame 0 → `Gap(0..4096)`.
  - `a_damaged_last_frame_is_a_truncation`: frame 9 → `Truncated { expected: 40_960, decoded: 36_864 }`.
  - `a_truncated_file_reports_what_is_missing`: cut in the middle of frame 6 → `decoded_frames == 24_576` and `Truncated { expected: 40_960, decoded: 24_576 }`.
  - `a_truncated_wav_reports_what_is_missing`: a WAV of 10 000 frames cut after 6 000 → `Truncated { expected: 10_000, decoded: 6_000 }`.
  - `non_finite_samples_are_reported_and_kept`: `[0.0, NaN, 0.5, INFINITY]` → `NonFinite { first_at: 1, count: 2 }`, and the samples reach the caller unchanged.
  - `a_change_of_channels_mid_stream_is_a_corrupt_packet`: a stereo FLAC with one valid mono frame inside → `CorruptPacket` or `Gap` at that frame, no panic, and every block has two channels.
  - `faults_are_capped_and_counted` (unit test in `faults.rs`): 1 500 pushes → 1 000 kept, 500 omitted.
  - `random_damage_never_panics` (proptest): any 1–20 bytes of a valid file overwritten → `open` fails or decoding ends, and a file with changed audio is never `Intact`.

- [ ] **Step 2: Run them.** `cargo test -p fi-decode --test it faults::` → FAIL.
- [ ] **Step 3: Implement.**
  - Gaps from timestamps for **FLAC only**, where they are exact sample counts. Other containers round them.
  - A decoder error on a packet → `CorruptPacket { at }`, and decoding goes on.
  - `Truncated` when the stream ends before `declared_frames`, for codecs where `is_lossless() == Some(true)`. `decoded` is the position where the last block ends, so a gap already reported is not counted again.
  - One `NonFinite` per file, updated as it is decoded.
- [ ] **Step 4: Run the tests** → PASS, then the gate. If a FLAC expectation fails because of how symphonia resynchronises, investigate with superpowers:systematic-debugging; adjust the **position** only with the evidence recorded as a `Ruling:`, never the requirement that damage is reported.
- [ ] **Step 5: Commit** `feat(decode): report damage with its position`

---

### Task 6: Every Phase 1 format, and whole-file checks

**Files:**
- Create: `crates/fi-decode/src/check.rs`, `examples/integrity.rs`
- Test: `tests/it/formats.rs`, `tests/fixtures/{alac,aiff,caf,mp3,aac,vorbis}/`

**Interfaces:**
- Produces:

```rust
pub struct FileCheck { pub info: StreamInfo, pub outcome: Outcome, pub integrity: Integrity }
/// `None` when `cancel` was set. It is read between blocks.
pub fn check_file(path: &Path, cancel: &AtomicBool) -> Result<Option<FileCheck>, OpenError>
```

- [ ] **Step 1: Make the fixtures** from the same 0.5 s synthetic signal, each under 100 KB, with commands and versions in `tests/fixtures/README.md`. ALAC in 16 and 24 bits; MP3 also in VBR without a length header.

- [ ] **Step 2: Write the failing tests** in `formats.rs`
  - `every_format_reports_its_codec`: a table of fixture → `Codec`, `is_lossless()`, 44 100 Hz, 2 channels; `format` is `None` for MP3, AAC and Vorbis.
  - `alac_and_aiff_are_bit_exact`: equal to the FLAC fixture of the same depth, sample by sample.
  - `formats_without_a_checksum_cannot_be_verified`: WAV, AIFF, ALAC and MP3 → `CannotBeVerified`, no faults.
  - `an_mp3_without_a_length_is_not_truncated`: `declared_frames == None`, no faults, at least 0.5 s decoded.
  - `the_content_decides_not_the_extension`: a FLAC named `.mp3` opens as `Codec::Flac`.
  - `not_audio_is_unsupported`: an empty file, a text file and a PNG named `.flac` → `Err(Unsupported)` or `Err(Malformed(_))`; a missing file and a folder → `Err(Io(_))`.
  - `a_cancelled_check_returns_none`.

- [ ] **Step 3: Run them.** `cargo test -p fi-decode --test it formats::` → FAIL.
- [ ] **Step 4: Implement** `check_file`. For MPEG audio without a `Xing`, `Info` or `VBRI` frame, symphonia estimates the length and trims the end: adapt `stored_length` and `mpeg_length_frame` from Fauste Player's `crates/fp-decode/src/symph.rs`, naming the origin in a comment.
- [ ] **Step 5: Write the example.** `cargo run --release -p fi-decode --example integrity -- <files or folders>` prints one line per file: name, codec, rate, depth, channels, integrity, faults in minutes and seconds.
- [ ] **Step 6: Run the tests** → PASS, then the gate.
- [ ] **Step 7: Commit** `feat(decode): check whole files in every phase 1 format`

---

### Task 7: Hardening, documentation and repository checks

**Files:**
- Create: `fuzz/Cargo.toml`, `fuzz/fuzz_targets/decode.rs`, `fuzz/seeds/decode/`, `.github/workflows/fuzz.yml`, `crates/fi-decode/tests/it/read_only.rs`, `docs/technical/{decoding,testing}.md`
- Modify: `.github/workflows/ci.yml`, `README.md`, `CLAUDE.md`, `docs/technical/README.md`

- [ ] **Step 1: Write `checking_a_file_leaves_it_unchanged`:** on a fixture copy marked read-only, content and modification time are equal before and after `check_file`, and the folder holds no new file. It may pass at once; it guards spec §9.
- [ ] **Step 2: Add the fuzz target** `decode`: the input is written to a temporary file and passed to `check_file`. Seeds are the fixtures. Run it for 60 s: no crash.
- [ ] **Step 3: Compare with the reference tool, locally.** Run the example over a local FLAC folder and `flac -ts` over the same files. Both must agree on every file. Record only the number of files and the total time in the ledger.
- [ ] **Step 4: Write `decoding.md` and `testing.md`,** and bring `README.md`, `CLAUDE.md` and `architecture.md` into line with the code.
- [ ] **Step 5: Commit** `test(decode): fuzz the decoder and guard the originals` and `docs: describe decoding and testing`
- [ ] **Step 6: Review and merge.** Fresh reviewer (superpowers:requesting-code-review); fix Critical and Important findings test-first. Open the pull request, wait for CI on the three systems, merge with `gh pr merge --merge --delete-branch`.
- [ ] **Step 7: Finish the GitHub settings,** now that the checks exist: add `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)`, `deny`, `title` and `commits` to the `protect-master` ruleset as strict required checks, and enable CodeQL's default setup. Verify by reading both back through the API.

---

## Left for later plans

- `fi-dsp`, `fi-analysis`, `fi-text`, `fi-cli`, `fi-app`, `fi-calibration` and `Config`: created by the plan that needs them.
- release-please and the release archives: plan 5. Nothing is published before the calibration of plan 3.
- Titles from tags: plan 4, where they are first shown.
