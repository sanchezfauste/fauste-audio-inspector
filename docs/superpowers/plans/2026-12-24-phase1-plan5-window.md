# Phase 1 · Plan 5 — Window and Releases Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `fauste-audio-inspector`, a window in which a person drops an album, reads what each file shows, and sees the evidence on a spectrogram; and the machinery to publish releases once the calibration allows it.

**Architecture:** `fi-analysis` gains a bounded spectrogram of a file or of a region of it, computed on demand. `fi-app` splits into a state without egui (`session`), which owns the pool and receives results through a channel, and views that only read it. Texts come from `fi-text`.

**Tech Stack:** Rust 1.98.1, eframe and egui 0.38, egui-phosphor 0.15, egui_kittest 0.38, rfd 0.18, serde and toml, tracing with tracing-appender, release-please v5.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`, §1.1, §3.4, §3.5, §4.3, §4.4, §8, §9, §10, §11.

## Global Constraints

Those of plans 1 to 4, and:

- The UI thread never decodes, scans folders, opens a dialog or waits (§3.5).
- Every state is shown with an icon **and** words, never colour alone (§8).
- Nocturne theme: dark, square corners, violet accent, Inter and Phosphor. Colours as in Fauste Player's `theme.rs`; the font files with their licences.
- `FAUSTE_INSPECTOR_HOME` moves all application data to one folder. Settings are read leniently: a wrong value is its default, and an unreadable file never stops the start.
- About shows the author's attribution with its link (`NOTICE`), the licence, the disclaimer and the third-party notices.
- Never "fake", never a probability of being fake.
- No release is published by this plan: the gate of §6.1 is closed.
- Branches `feat/phase1-app` (tasks 1–5) and `ci/phase1-releases` (task 6), one pull request each.

## Review Focus

1. **A whole collection dropped at once (thousands of files).** Expect: the window answers while it is listed and analysed; the list draws only the rows in view; memory stays bounded. Tasks 1, 2 and 3.
2. **A row removed, or everything cancelled, while its file is analysed.** Expect: a late result does not bring the row back or reach another row. Task 2.
3. **A file that is moved or deleted after its analysis.** Expect: the result stays; the spectrogram says that the file cannot be read. Tasks 1 and 4.
4. **A person without a mouse, or with a screen reader.** Expect: rows, `[show]`, the folded parts and the terms can be reached by keyboard and have names. Tasks 3 and 4.
5. **A damaged settings file, or a folder that cannot be written.** Expect: the window opens with defaults and says that settings are not kept. Task 5.

---

### Task 1: Spectrogram (`fi-analysis::spectrogram`)

**Files:** create `crates/fi-analysis/src/spectrogram.rs`, `crates/fi-analysis/tests/it/spectrogram.rs`; modify `lib.rs`.

**Produces:**
- `pub fn spectrogram(path: &Path, range: Option<FrameRange>, cancel: &AtomicBool) -> Result<Option<Spectrogram>, OpenError>`; without a range, the whole file.
- `pub struct Spectrogram { pub range: FrameRange, pub sample_rate: u32, .. }` with `columns() -> usize`, `channels() -> usize`, `column_range(column) -> FrameRange` and `level(channel: Option<usize>, column, row) -> Option<f32>` in dBFS; `None` as channel is the average power of all. Row 0 is 0 Hz and the last one half of the sample rate.
- `Spectrogram::MAX_COLUMNS: usize = 1024`, `Spectrogram::ROWS: usize = 513`; one byte per cell, 0.5 dB steps from 0 to −127.5 dBFS.

It is computed when a track is chosen, and not kept in the report: 1 MB for each track of a large collection would take gigabytes. A column covers a number of frames that doubles, joining columns in pairs by their highest level, whenever the 1024 are full: the length need not be known. A full-scale sine reads 0 dBFS.

- [ ] **Step 1: Failing tests:** `a_full_scale_sine_reads_0_dbfs_in_its_row`; `a_click_is_seen_at_its_time` (one loud sample in a long silence survives the joining); `a_long_signal_keeps_at_most_1024_columns`; `silence_is_the_lowest_level`; `channels_are_apart_and_the_average_is_of_power`; `a_region_agrees_with_the_whole`; `a_missing_file_is_an_error`; `a_cancelled_one_is_none`; `an_empty_file_has_no_columns`; `damage_does_not_move_what_follows`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. A five-minute CD track in under 2 s in release.
- [ ] **Step 5: Commit** `feat(analysis): compute spectrograms`

### Task 2: Session (`fi-app::session`)

**Files:** create `crates/fi-app/Cargo.toml`, `src/lib.rs`, `src/session.rs`, `tests/it/main.rs`, `tests/it/session.rs`.

**Produces:**
- `pub struct Session`, `Session::new(threads: Option<usize>, wake: impl Fn() + Send + Sync + 'static)`; `add(&mut self, paths: Vec<PathBuf>)` (lists in a thread; what is there already is not added twice); `update(&mut self)` (takes in what arrived, never waits); `remove(&mut self, id: TrackId)`; `cancel(&mut self)`; `clear(&mut self)`; `tracks(&self) -> &[Track]`; `progress(&self) -> Progress { done, all, listing }`.
- `pub struct Track { pub id: TrackId, pub path: PathBuf, pub state: TrackState }`; `pub enum TrackState { Waiting, Done(Arc<Report>), NotOpened(Arc<OpenError>), Crashed, Cancelled }`.

- [ ] **Step 1: Failing tests:** `results_arrive_without_waiting`; `the_same_folder_twice_adds_nothing`; `a_removed_track_does_not_come_back`; `cancel_leaves_finished_results`; `an_unreadable_path_is_a_row_with_its_reason`; `tracks_keep_the_order_of_the_disk`; `dropping_the_session_ends_its_jobs`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. **Step 5: Commit** `feat(app): keep the state of a session`

### Task 3: Window, list and result (`fi-app::ui`)

**Files:** create `src/main.rs`, `src/ui/{mod,theme,app,list,result}.rs`, `assets/fonts/`, `assets/licenses/`, `assets/icon/`, `tests/it/window.rs`; modify `fi-text/locales`.

**Consumes:** `Session`; `Texts::{explain, integrity, error}`. **Produces:** `pub struct InspectorApp`, `InspectorApp::new(session, texts, settings)`, implementing `eframe::App`.

An empty window invites to drop files, with the two buttons. Rows are grouped by folder, with icon, name and headline. The result shows headline, summary and Why? open; the other parts fold. Dialogs run in their own thread. Glossary terms (§1.3) are underlined and explain themselves on hover and focus.

- [ ] **Step 1: Failing tests (egui_kittest):** `an_empty_window_says_what_to_do`; `every_level_has_an_icon_and_words`; `choosing_a_row_shows_its_result`; `arrow_keys_move_through_the_list`; `a_list_of_10000_draws_only_what_is_seen`; `progress_and_cancel_are_shown_while_analysing`; `removing_a_row_keeps_the_file`; `terms_are_explained_by_keyboard`; `spanish_window_has_no_english`; `long_names_do_not_break_the_layout` at 900 × 600.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate; look at a screenshot in both languages. **Step 5: Commit** `feat(app): show results in a window`

### Task 4: Spectrogram view (`fi-app::ui::spectrogram`)

**Produces:** `pub struct View { pub range: FrameRange, pub hz: (f32, f32), pub channel: Option<usize> }`; `View::{zoom, pan, reset}` as pure functions; `[show]` sets `range` to that of the evidence and marks it, and marks its frequency when it has one.

Colours: a perceptually uniform dark-to-light scale, with a dBFS legend. Wheel zooms time, Ctrl + wheel frequency, dragging moves; buttons and keys do the same. A zoom below the detail of the whole asks for its region in the background and shows the whole meanwhile; a newer request cancels the older.

- [ ] **Step 1: Failing tests:** `zoom_keeps_the_point_under_the_pointer`; `a_view_never_leaves_the_track`; `show_moves_to_the_evidence_and_marks_it`; `the_readout_gives_time_frequency_and_level`; `a_newer_zoom_replaces_the_older`; `a_missing_file_is_said_and_the_result_stays`; `keys_do_what_the_wheel_does`; `the_colour_scale_grows_in_lightness`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate; screenshot. **Step 5: Commit** `feat(app): show the evidence on a spectrogram`

### Task 5: Settings, About, logs and documents

**Files:** create `src/{settings,paths,logging}.rs`, `src/ui/{settings,about}.rs`, `about.toml`, `about.hbs`; modify `README.md`, `CLAUDE.md`, `docs/user/`, `docs/technical/`.

**Produces:** `pub struct Settings { pub language: Option<String>, pub threads: Option<usize>, pub range_db: (f32, f32) }`, `Settings::load(&Path) -> (Self, Option<Problem>)`, `save(&self, &Path) -> io::Result<()>` (temporary file, then rename); `pub fn data_dir() -> Option<PathBuf>`.

- [ ] **Step 1: Failing tests:** `a_wrong_value_is_its_default_and_the_rest_is_kept`; `a_damaged_file_opens_with_defaults`; `the_home_variable_moves_everything`; `a_folder_that_cannot_be_written_is_said`; `language_changes_at_once`; `about_shows_the_attribution_and_its_link`; `analysing_leaves_the_file_unchanged` (content and time).
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. User guide with the window in both languages. **Step 5: Commit** `feat(app): add settings and about`
- [ ] **Step 6:** Whole-branch review, fix pass, pull request, merge.

### Task 6: Releases

**Files:** create `release-please-config.json`, `.release-please-manifest.json`, `.github/workflows/release-please.yml`, `.github/workflows/release-build.yml`, `scripts/package-release.sh`, `docs/technical/release-process.md`; modify `ci.yml`, `CLAUDE.md`, `README.md`.

As in Fauste Player, without its stores, site, signing or phone parts. The archives hold both programs, the licence, `NOTICE`, the third-party notices and the guide, for Linux x86_64, Windows x86_64 and macOS (both architectures), each with its SHA-256.

- [ ] **Step 1:** `scripts/package-release.sh` makes an archive locally; its programs start from the unpacked folder.
- [ ] **Step 2:** `release-build.yml` can be started by hand and builds the three systems without publishing. Expected: three archives as artifacts of the run.
- [ ] **Step 3:** release-please opens a release pull request. **It is not merged:** `release-process.md` names the gate of spec §6.1 and who decides.
- [ ] **Step 4: Commit** `ci: prepare releases`; review, pull request, merge.

## Self-Review

- **Coverage:** §8 adding, list, why and terms → tasks 2 and 3; spectrogram → 1 and 4; settings and about → 5; §9 unchanged files and logs → 5; §10 UI tests → 3 to 5; §11 releases → 6. Installers are Phase 5 of the roadmap.
- **Types:** `Spectrogram` and `spectrogram` (task 1) are what task 4 uses; `Session` and `Track` (task 2) what tasks 3 and 4 use.
