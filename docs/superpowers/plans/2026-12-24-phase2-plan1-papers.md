# Phase 2, plan 1: papers and albums — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** `fauste-inspect` says whether the log and checksums next to an album match its audio.

**Architecture:** `fi-dsp::checksum` holds the sums, `fi-analysis` feeds them in its single pass and puts them in `Report::sums`, `fi-model::rip` holds the rules A1–A6 as pure functions, and the new crate `fi-album` reads the papers and pairs them with reports.

**Spec:** `docs/superpowers/specs/2026-12-24-phase2-integrity-and-albums-design.md` (§3, §5, §6)

## Global Constraints

The rules of `CLAUDE.md`. Nothing from a private collection in the repository: papers in tests are written by the tests. A paper is untrusted input: 4 MiB at most, no panics.

## Review Focus

1. **A log in Russian, or in an encoding that is not Unicode.** Expect: its sums are read. Task 2.
2. **A folder with two discs, or bonus tracks.** Expect: no false `Differs`. Task 3.
3. **A 24-bit or 96 kHz album with a log of the CD.** Expect: nothing to compare with, not `Differs`. Task 3.
4. **A damaged or huge paper, or a binary renamed `.log`.** Expect: ignored, or said to be unreadable. Task 2.
5. **Files analysed in any order, or cancelled halfway.** Expect: an album is judged only when it is complete. Task 4.

### Task 1: Checksums

**Files:** create `crates/fi-dsp/src/checksum.rs`; modify `crates/fi-analysis/src/analyze.rs`; tests in both crates.

**Produces:** `fi_dsp::Crc32 { update(&[u8]), value() -> u32, len() -> u64 }`, `crc32_combine(a: u32, b: u32, len_b: u64) -> u32`; `fi_model::{TrackSums { frames: u64, crc: u32, crc_without_nulls: u32, middle: ArSum, first: ArSum, last: ArSum, only: ArSum }, ArSum { v1: u32, v2: u32 }}`; `Report::sums: Option<TrackSums>`.

- [ ] Failing tests: `crc_of_the_standard_check_value` (`"123456789"` → `cbf43926`); `combined_crcs_are_those_of_the_whole`; `accuraterip_of_a_known_track` (against the definition written out in the test, for each position in the disc); `a_track_shorter_than_the_skipped_sectors`; `only_cd_audio_has_sums`; `a_track_with_faults_has_none`.
- [ ] Implement; the last 2939 frames are known only at the end, so they are kept in a ring. PASS, gate, commit `feat(analysis): compute the checksums of a rip`.

### Task 2: Papers

**Files:** create `crates/fi-album/{Cargo.toml,src/lib.rs,src/paper.rs}`, tests.

**Produces:** `Paper { path, kind: PaperKind, tracks: Vec<PaperTrack>, disc_crc: Option<u32>, file_sums: Vec<FileSum> }`, `PaperTrack { number, crc: Option<u32>, v1: Option<u32>, v2: Option<u32>, confidence: Option<u32> }`, `read_paper(&Path) -> Result<Paper, PaperError>`.

- [ ] Failing tests: one for each shape of the spec's table; `a_log_is_read_in_any_language` (Cyrillic in UTF-16 and in a code page); `the_copy_crc_is_the_last`; `one_crc_is_that_of_the_disc`; `a_huge_or_binary_paper_is_refused`; `any_bytes_give_a_paper_or_an_error`.
- [ ] Implement, PASS, gate, commit `feat(album): read rip logs and checksums`.

### Task 3: Rules

**Files:** create `crates/fi-model/src/rip.rs`, `crates/fi-album/src/album.rs`.

**Produces:** `Album { folder, tracks: Vec<AlbumTrack>, papers: Vec<Checked>, coherence: Coherence }`, `album(folder: &Path, tracks: &[(PathBuf, Arc<Report>)]) -> Album`.

- [ ] Failing tests `a1_…` to `a6_…`, `a_log_of_another_album_does_not_belong`, `two_discs_keep_their_own_logs`, `a_high_resolution_album_has_nothing_to_compare`, `the_odd_track_is_named`.
- [ ] Implement, PASS, gate, commit `feat(album): compare an album with its papers`.

### Task 4: Command line, texts and documents

- [ ] Failing tests: `an_album_that_matches_says_so`, `a_copied_log_is_noticed_and_gives_exit_code_1`, `an_album_without_papers_says_nothing_bad`, in both languages.
- [ ] Implement; user guide, README, architecture, `release-please-config.json` (new crate). Check against the local discs. Gate, commit, review, pull request.
