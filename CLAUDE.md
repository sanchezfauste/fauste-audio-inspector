# CLAUDE.md — guide for AI agents working on Fauste Audio Inspector

This is the **canonical** guide for agents (Claude Code and any other).
[`AGENTS.md`](AGENTS.md) points here, and the two must never diverge: edit
this file and keep `AGENTS.md` a pointer.

Fauste Audio Inspector is a desktop application in Rust (Linux, Windows,
macOS) that examines audio files and explains what their signal shows: is a
lossless file really lossless, is it intact, how was it mastered. The
binding design is
[`docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`](docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md).

## Non-negotiable rules

1. **Language.**
   - All code, identifiers, comments, docs, specs, plans and commit messages
     are in **English**.
   - Answer the maintainer in the language they write in (usually Spanish).
   - UI and command-line strings are Fluent messages; `en-US` is the source
     and every other language is written with every change (spec §1.1).
2. **Product names.** Never name other audio analysis or inspection
   applications anywhere. Codecs, containers, the encoders used in
   calibration, AccurateRip, CTDB and the rip-log formats are facts the user
   needs, and are allowed (spec §1.2).
3. **Conventions over invention.** Use established audio terms and the
   glossary of spec §1.3, Rust API guidelines, Conventional Commits, SemVer,
   Keep a Changelog.
4. **Evidence, not certainty.** Every statement traces back to a
   measurement. A false accusation is worse than a missed fake. Never show a
   "probability of being fake": only measured percentages and counts
   (spec §4.3). Never say "fake" in the interface; say what was found.
5. **Verdict rules live in `fi-model`** as pure functions, one test per rule
   of spec §4.2, named after it (`v1_…`).
6. **Detector thresholds are not configuration.** They come from calibration
   and live in one versioned table; changing one means calibrating again
   (spec §5, §6). Never adjust them to the held-out set.
7. **Originals are read-only.** Files are opened for reading; nothing is
   written next to them.
8. **No network access** of any kind, and no telemetry.
9. **Never hide damage.** A skipped packet, a gap or an invalid sample is
   reported with its position, never repaired in silence.
10. **Never crash on bad data.** Audio and tags are untrusted input: they
    degrade to a named error or a reported fault.
11. **Safety lints.** `unsafe_code` is forbidden; `unwrap`, `expect` and
    `panic` are denied outside tests; the decoding and analysis crates deny
    `clippy::indexing_slicing` (use `get`).
12. **The UI never blocks.** No decoding, folder scans, dialogs or waits on
    the UI thread.
13. **Reference audio is never committed**, nor the names of its tracks. The
    repository holds synthetic signals and freely licensed audio only
    (spec §6.1).
14. **Licence.** `GPL-3.0-or-later` plus the attribution term in `NOTICE`
    (section 7(b)): the About window must keep showing the author
    attribution with its link. New crates inherit `license.workspace = true`.
15. **Shared code** lives in [Fauste Core](https://github.com/sanchezfauste/fauste-core):
    audio output, file decoding and signal processing for every Fauste
    application. This one does not use it yet, and `fi-decode` stays its own
    (spec §3.2). Look there before writing something general with audio. Code
    enters it when two applications use it, or when one uses it and others
    could reuse it as it is. [Its guide](https://github.com/sanchezfauste/fauste-core/blob/master/docs/technical/using.md)
    says how to use it and how to bring code to it.

## Commands

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                          # no audio device or display needed
cargo test -p <crate> --test it <file>::<name>  # focused run (one integration binary per crate)
cargo deny check                                # after dependency changes
scripts/prune_target.py                         # free disk: old builds (`pre-push` runs it over 10 GB)
python3 -m unittest discover -s scripts/tests    # its tests
scripts/package-release.sh x86_64-unknown-linux-gnu  # a portable archive in dist/
scripts/package/linux.sh x86_64-unknown-linux-gnu && scripts/package/try-linux.sh  # the packages, tried in containers
scripts/site/build.sh [out]                     # the website: landing page + mdBook guide (default target/site)
scripts/site/check-links.sh <out>               # dead links in the built site
scripts/site/check-translations.sh [out]        # the guides of docs/i18n mirror docs/user; site/locales match en.toml
python3 scripts/site/landing.py hash            # the [source-hash] of the landing page's English texts
python3 scripts/site/guide.py changed [lang]    # English guide pages changed since each translation
python3 -m unittest discover -s scripts/site/tests -p 'test_*.py' && node --test 'scripts/site/tests/*.test.js'
scripts/site/screenshots.sh [--lang es-ES] [--out <dir>]  # the pictures of the README and the guide (Xvfb)
scripts/site/compare-screenshots.sh <new-dir>   # which of them really changed
scripts/check-commits.sh origin/master          # commit subjects vs Conventional Commits
cargo run --release -p fi-app -- <files or folders>                           # the window
cargo run --release -p fi-cli -- --why <files or folders>                     # fauste-inspect
cargo run --release -p fi-decode --example integrity -- <files or folders>   # one line per file
cargo run --release -p fi-analysis --example report -- <files>                # the detectors, on some files
cargo run --release -p fi-calibration -- run <list> <results> --set tuning    # see docs/technical/calibration.md
(cd fuzz && cargo +nightly fuzz run decode corpus/decode ../crates/fi-decode/tests/fixtures -- -max_total_time=60)
```

Only commit when fmt, clippy and the whole test suite pass:

```sh
if cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings \
   && cargo test --workspace; then git commit ...; fi
```

## Workflow and skills

The project uses the **superpowers** skills in Claude Code:

| When | Skill |
|---|---|
| New feature, phase or behaviour change | `superpowers:brainstorming` → update the spec in `docs/superpowers/specs/` |
| Turning a spec into work | `superpowers:writing-plans` → `docs/superpowers/plans/YYYY-MM-DD-phaseN-planM-<topic>.md` |
| Implementing a plan | `superpowers:executing-plans` (inline, the default here) or `superpowers:subagent-driven-development` |
| Any code | `superpowers:test-driven-development`: watch every new test fail first |
| Any bug or unexpected output | `superpowers:systematic-debugging` |
| Before saying "done" | `superpowers:verification-before-completion` |
| End of a plan | `superpowers:requesting-code-review` with a fresh reviewer on the most capable model; fix Critical and Important findings test-first, defer the Minor ones in the ledger |
| Merging | `superpowers:finishing-a-development-branch` |

Progress ledgers live in `.superpowers/sdd/<plan>/progress.md` (git-ignored).
Record every deviation from a plan as
`Ruling: <decision> — <why> — <cost if wrong>`.

### Hooks and project agents (`.claude/`)

`.claude/settings.json` runs three hooks (bash and `jq`):

- `rustfmt-on-edit.sh` formats each `.rs` file an agent edits.
- `guard-protected-files.sh` refuses edits to `CHANGELOG.md` and
  `.release-please-manifest.json` (release-please owns them).
- `guard-confidential-names.sh` enforces rule 2: before a commit, a push or
  `gh` text goes out, it looks for the names listed in a local file
  (`$FAUSTE_INSPECTOR_FORBIDDEN_NAMES`, else
  `~/.config/fauste-audio-inspector/forbidden-names.txt`; one name per line,
  whole words, case-insensitive, `=` for case-sensitive). The list is never
  committed; without it the hook does nothing.

The read-only agent `docs-sync-checker` (`.claude/agents/`) checks a branch
against "Documentation is part of every change" before its pull request.

### Finding code

When a local CodeGraph index exists (`.codegraph/`, git-ignored; built by
the maintainer with `codegraph init`), use `codegraph_explore` (pass this
repo as `projectPath`) before grep or reading files.

### Pull requests

Every change reaches `master` through a pull request on GitHub; nothing is
merged locally.

1. Branch from an up-to-date `master`: `feat/…`, `fix/…`, `docs/…`,
   `ci/…`, `chore/…`.
2. Commit with fmt, clippy and the whole suite green (see Commands).
3. Push the branch and open a PR with `gh pr create`, following
   `.github/pull_request_template.md`. The title is a Conventional Commit
   summary.
4. Wait for CI on all three OSes (`gh pr checks --watch`). A red check is
   fixed on the branch, never bypassed.
5. When the review is done and CI is green, merge with
   `gh pr merge --merge --delete-branch`, then update the local `master`.

### Documentation is part of every change

A change is not done until everything that describes it says the same:

- `README.md`;
- the user guide in `docs/user/`, in English only: the translations in
  `docs/i18n/` are made again with AI before each release, never in a feature
  pull request;
- the technical docs in `docs/technical/`;
- the spec when behaviour changes, and the plan;
- this file when the workflow, commands or layout change;
- UI strings in every locale file;
- the texts of the landing page and the privacy policy in every `site/locales`
  file: `en.toml` is the source, and each translation takes its new
  `[source-hash]`. A new language of the guide also needs its
  `site/locales/<lang>.toml`.

`docs/images` is not retaken by hand: the `screenshots` workflow opens a pull
request after a change of the window reaches `master`. How the website, the
pictures and the translations are made is in
`docs/technical/release-process.md`.

## Commits and releases

- Conventional Commits: `type(scope)!: summary`. Types: `feat`, `fix`,
  `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `style`,
  `revert`. Scopes are crate names without `fi-` (`model`, `decode`, `dsp`,
  `analysis`, `text`, `cli`, `app`, `calibration`, `listen`) or areas (`deps`, `ci`,
  `docs`). `.githooks/commit-msg` checks the subject
  (`git config core.hooksPath .githooks` once per clone).
- The body explains *why*. Agent commits end with the co-author trailer the
  harness provides.
- SemVer, by release-please. It does nothing until the maintainer adds
  `.release-please-manifest.json`: nothing is published before the calibration
  covers the styles of spec §6.1 (`docs/technical/release-process.md`). **Agents
  never add that file, nor merge a release pull request.**
- A new crate needs its entry in `release-please-config.json`.

## Where things are

| Path | Content |
|---|---|
| `crates/fi-model` | Domain types and pure rules: streams, integrity, evidence, the verdict rules |
| `crates/fi-decode` | Exact decoding, on symphonia (`symph.rs`) and part by part (`parts.rs`: WavPack, Monkey's Audio, DSD): every channel, original samples, faults with their position, checksums |
| `crates/fi-dsp` | Pure transforms: windows, power spectra, MDCT, the MP3 filterbank, the checksums of rips |
| `crates/fi-analysis` | Detectors D1–D9, the mastering meter, `analyze` (one pass, one report), `spectrogram`, and every threshold in `src/thresholds.rs` |
| `crates/fi-album` | A folder as an album: reads rip logs and checksums (untrusted input) and compares them with the audio |
| `crates/fi-listen` | Comparing by ear: the passage, its MP3 through LAME, lining two up, the blind test as a pure state machine, and the device (`cpal`, ALSA on Linux) |
| `crates/fi-text` | Reports as sentences: every string a person reads, in `locales/<tag>/main.ftl` |
| `crates/fi-cli` | The command `fauste-inspect` |
| `crates/fi-app` | The window: `session` (tracks and their analysis), `cache` and `library` (kept between sessions), `filter`, `settings`, and `ui` |
| `crates/fi-calibration` | Developer tool, never shipped: reference recordings, their versions and the published tables. It needs `ffmpeg`; its tests do not |
| `vendor/` | `opus-decoder` with a fast transform; its `VENDORED.md` says what changed |
| `fuzz/` | The `decode` fuzz target (its own workspace; needs nightly and `cargo-fuzz`) |
| `docs/superpowers/specs` | The binding design spec |
| `docs/superpowers/plans` | Implementation plans |
| `docs/user`, `docs/images` | The user guide (English, the source; `SUMMARY.md` is its order) and its pictures |
| `docs/i18n/<lang>`, `docs/book-assets` | The AI translations of the guide, and its language menu and notice |
| `docs/technical` | Technical documentation |
| `.github/` | CI (`ci.yml`), commit checks (`commits.yml`), nightly fuzzing (`fuzz.yml`), releases (`release-please.yml`, `release-build.yml`), the website (`pages.yml`), its pictures (`screenshots.yml`), `actions/apt-install` (Ubuntu packages, cached), Dependabot, the PR and issue templates |
| `packaging/` | What describes the program to each system: icons, desktop entry, WiX source, `Info.plist` |
| `scripts/` | `check-commits.sh`, `check-release-bump.sh`, `package-release.sh`; in `package/`, a script that builds the installers of each system and one that tries them; in `site/`, what builds the website and takes its pictures |
| `site/` | The landing page and the privacy policy, with their texts in `site/locales/<lang>.toml` |

## Testing notes

- The window is tested without a display (`egui_kittest`): tests find things
  by what a screen reader is told. `FAUSTE_INSPECTOR_HOME` gives a run its own
  settings and logs.
- The window keeps results between sessions: a change of what a `Report` holds,
  or of what a detector finds, raises `REPORT_VERSION` (`fi-analysis`). A test
  notices a new shape, not a new finding.
- Integration tests: one binary per crate. A new test file goes into
  `crates/<crate>/tests/it/` with a `mod` line in `tests/it/main.rs`.
- The pictures of the guide come from `crates/fi-app/examples/screenshots.rs`,
  which presses the buttons of the window by their names: a control that
  changes its name or its place may need a change there.
- Test files are written by helpers in the tests' support modules where a
  writer can produce them; the committed fixtures are synthetic, and their
  README records how they were made.
