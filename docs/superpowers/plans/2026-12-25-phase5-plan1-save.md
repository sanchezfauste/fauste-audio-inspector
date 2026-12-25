# Saving a result Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A person saves what the program says of a track or an album, as text or as a picture.

**Architecture:** `fi-text` writes reports, for the command and the window. `fi_app::export` draws the picture into an image of its own with the fonts of the application, and writes files from a thread. The window only asks where.

**Tech Stack:** ab_glyph and png (both already in the tree), rfd.

**Spec:** `docs/superpowers/specs/2026-12-25-phase5-version-1-design.md` §3

## Global Constraints

- The program writes only `.txt` and `.png`, and only where the person says.
- The report keeps the limits. It has names, never paths.
- The same input gives the same picture, byte by byte.
- Nothing blocks the window.
- Every string in `en-US` and `es-ES`.

## Review Focus

- Names that are very long, in other alphabets, with line ends or control characters, or not text at all.
- A place that cannot be written, a full disk, a folder that went away.
- Audio chosen as the place to save.
- Tracks without figures: too short, silent, lossy, damaged, of 1 or 6 channels, 8 kHz or DSD.
- The track, the language or the list changing while the system asks where.

### Task 1: The report as text

**Files:** create `crates/fi-text/src/report.rs`, test `crates/fi-text/tests/it/report.rs`; modify `crates/fi-cli/src/main.rs`

**Interfaces:**
- `fi_text::printable(text: &str) -> String` (from the command)
- `Texts::sections(&self, explanation: &Explanation) -> Vec<(String, Vec<String>)>`: heading and lines, in order, without the empty ones. The command uses it.
- `Texts::track_report(&self, name: &str, report: &Report) -> String`
- `Texts::album_report(&self, name: &str, album: &Album) -> String`: the album, then each track by name, those not opened included

- [ ] Tests: `a_report_has_the_result_its_reasons_and_its_limits`, `a_name_cannot_forge_a_line`, `an_album_has_all_of_its_tracks`; in the command, `why_says_the_same_as_a_report`
- [ ] Implement; commit `feat(text): write a result as a report`

### Task 2: The picture

**Files:** create `crates/fi-app/src/export.rs`, test `crates/fi-app/tests/it/export.rs`; modify `ui/spectrogram.rs` (share the marks of the scales)

**Interfaces:**
- `export::picture(texts: &Texts, name: &str, report: &Report, spectrogram: &Spectrogram, levels: (f32, f32)) -> Picture` with `Picture { width: usize, height: usize, rgb: Vec<u8>, texts: Vec<([f32; 4], String)> }` (the texts and their boxes are for the tests)
- `Picture::png(&self) -> io::Result<Vec<u8>>`

- [ ] Tests: `a_tone_is_drawn_at_its_frequency`, `every_text_is_inside_and_none_over_another` (each language, a long name, each kind of track), `the_same_track_gives_the_same_picture`, `the_file_is_a_png_of_that_size`
- [ ] Implement; commit `feat(app): draw a result as a picture`

### Task 3: The button

**Files:** modify `ui/{app,result}.rs`, locales, both guides, README, architecture

**Interfaces:**
- `export::place(chosen: &Path, ending: &str) -> PathBuf`: with the ending, whatever it had
- `Asked::Save(Save)`, `enum Save { Track, Album, Picture }`

- [ ] Tests: `no_place_is_one_of_audio`, `a_name_is_offered_that_every_system_takes`; window: `the_button_offers_what_can_be_saved`, `what_was_saved_is_said`, `what_could_not_be_saved_is_said`
- [ ] Implement; whole gate; commit `feat(app): save a report or a picture`
