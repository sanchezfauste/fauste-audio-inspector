# Phase 1 · Plan 4 — Texts and Command Line Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `fauste-inspect` analyses files and folders and explains each result in English or Spanish, in words a person who is not an expert understands.

**Architecture:** `fi-text` turns a `Report` into sentences: pure functions over Fluent messages, shared by the command line and the window. `fi-analysis` gains the job pool. `fi-cli` finds the files, runs the pool and prints in order.

**Tech Stack:** Rust 1.98.1, fluent-bundle 0.16.0, fluent-syntax 0.12.0 (tests), unic-langid 0.9.6, sys-locale, rayon 1.12.0, clap 4.6.10.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`, §1.1, §1.3, §3.5, §4.3, §4.4, §7, §9.

## Global Constraints

Those of plans 1 to 3, and:

- Every string a person reads is a Fluent message. `en-US` is the source; `es-ES` has exactly the same messages with the same variables.
- Never "fake", never a probability of being fake, never "delete it" (§4.3, §4.4).
- Each percentage or count comes from the report or from the calibration table, and is shown with its total.
- Control characters in file names and tags never reach the terminal.
- Exit codes of §7: 0, 1, 2; 2 wins over 1.
- Branch `feat/phase1-cli`.

## Review Focus

1. **A file name with escape sequences or a newline.** Expect: shown as replacement characters. Task 3.
2. **A folder link that points to its own parent.** Expect: the scan ends, and no file is analysed twice. Task 3.
3. **A panic while one track is analysed.** Expect: "could not be analysed" for it, and the rest goes on. Task 2.
4. **Output into a pipe that closes early (`| head`).** Expect: it stops quietly, without a panic. Task 3.
5. **A result that says more than its evidence.** Expect: each sentence has a test with the report it comes from. Task 1.

---

### Task 1: Explanations (`fi-text`)

**Produces:**
- `pub struct Texts`, `Texts::new(tag: &str) -> Self`, `pub const LOCALES: &[Locale]`, `pub fn choose(wanted: Option<&str>, system: Option<&str>) -> &'static str` (exact tag, then same language, then `en-US`).
- `pub struct Explanation { pub headline: String, pub summary: String, pub evidence: Vec<Evidence>, pub alternatives: Vec<String>, pub advice: Vec<String>, pub limits: Vec<String>, pub calibration: Vec<String> }`, with `pub struct Evidence { pub text: String, pub ranges: Vec<FrameRange> }`.
- `Texts::explain(&self, &Report) -> Explanation`; `Texts::integrity(&self, &Report) -> String`; `Texts::error(&self, &OpenError) -> String`.

- [ ] **Step 1: Failing tests:** `both_languages_have_the_same_messages`; `every_level_reason_and_limit_has_a_text`; `evidence_in_a_result_that_was_not_assessed_is_still_shown`; `v6_part_of_a_track_is_named_by_its_time`; `v10_no_indications_says_what_it_cannot_rule_out`; `counts_are_shown_with_their_total`; `partial_coverage_is_said` ("4 of 20 parts could be examined", from `Report::coverage`); `no_text_uses_a_forbidden_word`; `each_kind_of_evidence_has_an_innocent_explanation`; `an_unknown_language_falls_back_to_english`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. **Step 5: Commit** `feat(text): explain results in plain words`

### Task 2: Job pool (`fi-analysis::Pool`)

**Produces:** `Pool::new(threads: Option<usize>)` (default: one fewer than the cores, at least one); `Pool::submit(&self, id: u64, path: PathBuf, done: impl FnOnce(u64, JobResult) + Send + 'static) -> Job`; `Job::cancel(&self)`; `pub enum JobResult { Report(Box<Report>), NotOpened(OpenError), Cancelled, Crashed }`.

- [ ] **Step 1: Failing tests:** `every_job_gets_one_answer`; `a_cancelled_job_says_so`; `a_panic_is_an_answer_and_the_others_go_on`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. **Step 5: Commit** `feat(analysis): analyse files in a pool`

### Task 3: `fauste-inspect` (`fi-cli`)

- Folders are read recursively in natural order by path. Links to folders are not followed. Files are recognised by the extensions of `fi_decode::EXTENSIONS`; a file named as an argument is always tried.
- Results are printed in list order as soon as they and all before them are ready. Colour is not used: words carry the result.
- `--why`, `--lang <tag>`, `--jobs <n>`, `--help`, `--version`. Ctrl+C stops at once.

- [ ] **Step 1: Failing tests** on the built binary: `a_clean_folder_ends_with_0`; `a_damaged_file_ends_with_1`; `an_unreadable_file_ends_with_2_and_the_rest_is_shown`; `a_wrong_argument_ends_with_2`; `results_keep_the_order_of_the_folder`; `escape_sequences_in_names_are_not_printed`; `a_link_to_the_parent_folder_ends`; `a_closed_pipe_is_quiet`; `why_prints_the_four_parts`; `spanish_is_spanish`.
- [ ] **Step 2–4:** FAIL, implement, PASS, gate. **Step 5: Commit** `feat(cli): add fauste-inspect`

### Task 4: User guide and documents

- [ ] `docs/user/` in English and Spanish: what each result means, what it cannot tell, what to do next, and the command line. `README.md`, `CLAUDE.md` and the technical documents say the same. Commit `docs: add the user guide`, then review and merge as in plan 1.
