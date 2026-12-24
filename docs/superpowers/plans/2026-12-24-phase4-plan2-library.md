# The library and its cache Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The window opens with the list of the last time and its results, and finds what matters in a large collection.

**Architecture:** Reports become `serde` values. `fi_app::store` reads and writes one checked binary file. `fi_app::cache` keeps one report per file of audio, and the threads of the pool ask it first. The session tells what was added and what was taken off; the window saves that. `fi_app::filter` says which tracks are on show.

**Tech Stack:** serde, postcard, md-5 (both kinds of file end in their MD5).

**Spec:** `docs/superpowers/specs/2026-12-24-phase4-formats-and-library-design.md` §5

## Global Constraints

- A folder of 10,000 tracks already analysed is shown with its results in less than 10 s, and the window answers all the time.
- A stored result that cannot be read is as if it did not exist.
- The names of the stored results do not show the paths.
- The command line does not use the cache.
- No reading, writing or measuring of folders on the UI thread.
- Every string in `en-US` and `es-ES`.

## Review Focus

- A file replaced by another of the same size within the resolution of the clock, or while it is analysed: no wrong result may be stored for good.
- A disk that is not mounted when the application opens: the list must survive it.
- A folder of the cache that cannot be written, or is full: the analysis goes on.
- Two windows open at the same time: neither breaks the files of the other.
- `Delete`, the arrows and Home typed in the search box: they edit the text, and take nothing off the list.
- A new version of the program with another shape of the report: old results are not read as something else.

### Task 1: Results are kept

**Files:**
- Modify: types of `fi-model`, `fi-decode` (`Outcome`) and `fi-analysis` (`Report` and its parts): derive `Serialize, Deserialize`
- Modify: `crates/fi-analysis/src/pool.rs`
- Create: `crates/fi-app/src/store.rs`, `crates/fi-app/src/cache.rs`; test `crates/fi-app/tests/it/cache.rs`
- Modify: `crates/fi-app/src/{paths,session}.rs`

**Interfaces:**
- `fi_analysis::REPORT_VERSION: u32`, raised when the shape of `Report` or what a detector finds changes
- `Pool::run(&self, work: impl FnOnce(&AtomicBool) -> JobResult + Send + 'static, done: impl FnOnce(JobResult) + Send + 'static) -> Job` becomes public
- `store::write<T: Serialize>(file: &Path, value: &T) -> io::Result<()>`; `store::read<T: DeserializeOwned>(file: &Path) -> Option<T>`
- `Cache::new(folder: PathBuf) -> Self`; `Cache::analyze(&self, path: &Path, cancel: &AtomicBool) -> Result<Option<Report>, OpenError>`; `Cache::size(&self) -> u64`; `Cache::forget(&self) -> io::Result<()>`
- `Session::with_cache(self, cache: Option<Cache>) -> Self`; `paths::cache_dir() -> Option<PathBuf>` (`<home>/cache` when `FAUSTE_INSPECTOR_HOME` is set)

The file is named by the MD5 of the path without links; size, time and versions are inside, so that a file that changes replaces its result.

- [ ] Tests (fail first): `a_result_is_read_and_not_worked_out_again` (stored reports equal, and a report changed on disk by the test is what comes back); `a_file_that_changed_is_analysed_again` (size; time); `a_broken_result_is_as_if_it_were_not_there` (cut, one byte changed, empty, another version); `the_names_do_not_show_the_paths`; `a_damaged_file_is_not_kept` (a fault may be of the disk that was read); `a_folder_that_cannot_be_written_stops_nothing`; `forgetting_leaves_nothing_and_says_how_much_there_was`, which leaves files of others alone; in `fi-analysis`, `the_shape_of_a_report_is_that_of_its_version` (MD5 of a fixed report in postcard)
- [ ] Implement, run, commit `feat(app): keep the results of the analysis`

### Task 2: The list is kept

**Files:**
- Create: `crates/fi-app/src/library.rs`; test `crates/fi-app/tests/it/library.rs`
- Modify: `crates/fi-app/src/{settings,session,main}.rs`, `ui/{app,dialogs}.rs`, locales

**Interfaces:**
- `Library { added: Vec<PathBuf>, removed: BTreeSet<PathBuf> }`: `load(file: &Path) -> Self`, `save(&self, file: &Path) -> io::Result<()>` (deletes the file when it is empty)
- `Session::library(&self) -> &Library`, `Session::restore(&mut self, library: Library)`, `Session::revision(&self) -> u64` (grows with each change of the tracks, their results or their albums)
- `Settings::keep_list: bool` (`true`)
- `InspectorApp::new(ctx, settings, home: Option<Home>)` with `Home { settings: PathBuf, list: PathBuf, cache: Option<PathBuf> }`; `InspectorApp::open(paths)` adds files and chooses the first of them

- [ ] Tests (fail first): `the_list_comes_back_with_new_files_and_without_those_gone`; `a_track_taken_off_does_not_come_back` until it is added again; `an_emptied_list_stays_empty`; `a_disk_that_is_not_there_does_not_lose_the_list`; `names_that_are_not_text_are_kept` (unix); window: `the_list_is_there_the_next_time`, `it_is_not_with_the_setting_off` (and its file is gone), `files_given_at_the_start_are_chosen`, `stored_results_are_forgotten_from_the_settings`
- [ ] Implement, run, commit `feat(app): keep the list between sessions`

### Task 3: Finding tracks

**Files:**
- Create: `crates/fi-app/src/filter.rs`; test `crates/fi-app/tests/it/filter.rs`
- Modify: `ui/{list,app}.rs`, locales

**Interfaces:**
- `enum Show { All, Attention, Listen, NotAssessed }`, `Show::EVERY: [Show; 4]`
- `Filter { show: Show, name: String }`; `Filter::pick(&self, session: &Session) -> Picked { tracks: Vec<TrackId>, counts: [usize; 4] }`. The counts are of the tracks that the name lets through. A name matches the file or its folder, without regard to case, all its words in any order.
- Attention: `Damaged`, `AlmostCertain`, `Suspicious`, or a track that differs from its paper. Listen: `Finding::Places` of dropouts, stuck or clicks, or cut at the end. NotAssessed: that headline, not opened, crashed or cancelled.

- [ ] Tests (fail first): one per choice; `every_word_must_be_there_in_any_order`; window: `the_box_finds_by_name`, `delete_in_the_box_takes_nothing_off`, `nothing_found_is_said`
- [ ] Implement; the picked rows are worked out again only when the filter or `Session::revision` changes. Commit `feat(app): find tracks by name and by result`

### Task 4: Ten thousand tracks, and documents

- [ ] Example `crates/fi-app/examples/large.rs <folder>`: makes 10,000 small WAV files, analyses them, and times a second session until it is idle and the longest `update`
- [ ] Run it in release. Expected: under 10 s, no `update` over 50 ms
- [ ] README, `CLAUDE.md`, `docs/technical/architecture.md`, both guides, spec §5 and roadmap; whole gate; commit `docs: describe the library`
