<h1 align="center">Fauste Audio Inspector</h1>

<p align="center"><strong>Is this lossless file really lossless? See the evidence, explained in plain language.</strong></p>

<p align="center">
  <a href="https://github.com/sanchezfauste/fauste-audio-inspector/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sanchezfauste/fauste-audio-inspector/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licence: GPL-3.0-or-later" src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue.svg"></a>
  <img alt="Platforms: Linux, Windows, macOS" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
</p>

<p align="center">
  <a href="docs/technical/README.md"><strong>Technical documentation</strong></a>
  &middot;
  <a href="docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md"><strong>Design spec</strong></a>
</p>

**Fauste Audio Inspector** is a desktop application for Linux, Windows and
macOS, written in Rust, that examines audio files and explains what their
signal shows. It is meant for people who care about their music collection
and are not audio engineers: first the result and the reasons for it, then
the graphs and the figures. Everything runs on your computer, and your files
are never modified.

> **In development: there is nothing to install yet.** Built from source, the
> window and the command `fauste-inspect` already say whether files are damaged,
> whether they show a lossy origin and how they were mastered. The detectors have been
> [measured](docs/technical/calibration.md) on recordings by one artist only;
> see the [Roadmap](#roadmap).

> **Built with AI assistance, provided as is.** Fauste Audio Inspector and
> its documentation were developed with substantial help from AI tools. It
> comes without any warranty and you use it at your own risk: see the
> [Disclaimer](#disclaimer).

## Contents

[What it will tell you](#what-it-will-tell-you) · [Formats](#formats) · [Build from source](#build-from-source) · [Develop](#develop) · [How it is built](#how-it-is-built) · [Roadmap](#roadmap) · [Documentation](#documentation) · [Sibling projects](#sibling-projects) · [Working with AI agents](#working-with-ai-agents) · [Contributing](#contributing) · [Security](#security) · [Disclaimer](#disclaimer) · [Licence](#licence)

## What it will tell you

- **Where the audio comes from:** whether a lossless file shows traces of an
  MP3, an AAC or another lossy source, of a lower sample rate, or of fewer
  bits than it claims.
- **Whether the file is intact:** the checksum stored in a FLAC against its
  audio, and any damage with its position.
- **Whether an album is the rip its papers describe:** the logs and checksums
  next to it (AccurateRip sums included), compared with the audio on your own
  computer.
- **What is worth a listen:** instants of complete silence, stuck samples, clicks
  and sudden ends, with their time.
- **How sure it is, and why:** "no indications", "suspicious" or "lossy
  almost certain", always with the evidence, what else could explain it and
  what you can do.
- **How it was mastered:** dynamics, loudness, true peak,
  clipping and more, as concrete findings with their time, never as a single
  score.
- **Whether you hear the difference:** a passage of a track next to its own MP3,
  or next to another edition, and a blind test that counts.

It never shows a "probability of being fake". That depends on how common
fakes are among your own files, which no program can know. It shows what it
measured, and how the same result behaved on recordings of proven origin.

## Formats

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio and DSD (DSF and DSDIFF);
MP3, AAC (M4A), Ogg Vorbis and Opus are also read, to say what they are. Only
FLAC, WavPack and Monkey's Audio carry checksums of their audio, so only they
can be called intact: for the others the answer is "damaged" or "cannot be
verified". WavPack in hybrid mode, or with more than two channels, Monkey's Audio
with floating-point samples, and DSD compressed with DST are not supported.

## Build from source

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.98.1, edition
2024). Install [rustup](https://rustup.rs); it picks the right version by
itself. No system package is needed besides a C compiler and, on Linux, the
headers of ALSA:

- **Linux:** `sudo apt install build-essential libasound2-dev` (Debian,
  Ubuntu) or the equivalent;
- **Windows:** the Visual Studio Build Tools with the *Desktop development
  with C++* workload;
- **macOS:** `xcode-select --install`.

```sh
git clone https://github.com/sanchezfauste/fauste-audio-inspector.git
cd fauste-audio-inspector
cargo test --workspace
cargo run --release -p fi-app      # the window
```

## Develop

### Workspace

| Crate | Role |
|---|---|
| [`fi-model`](crates/fi-model) | Domain types and pure rules: what was measured and what it means |
| [`fi-decode`](crates/fi-decode) | Exact decoding: original samples of every channel, and every fault with its position |
| [`fi-dsp`](crates/fi-dsp) | Windows, spectra, the transforms of lossy codecs at any alignment, and the checksums of rips |
| [`fi-analysis`](crates/fi-analysis) | The detectors, and the analysis of a file in one pass |
| [`fi-album`](crates/fi-album) | Reads the rip logs and checksums next to an album and compares them with its audio |
| [`fi-listen`](crates/fi-listen) | Two passages that differ only in their sound, the blind test, and the device to hear them |
| [`fi-text`](crates/fi-text) | Explains results in plain words, in eleven languages |
| [`fi-cli`](crates/fi-cli) | The command `fauste-inspect` |
| [`fi-app`](crates/fi-app) | The window, `fauste-audio-inspector` |
| [`fi-calibration`](crates/fi-calibration) | Developer tool: measures the detectors on reference recordings |

### Everyday commands

```sh
cargo fmt --all                                        # format
cargo clippy --workspace --all-targets -- -D warnings  # lint (CI fails on any warning)
cargo test --workspace                                 # all tests: no audio device or display needed
cargo deny check                                       # licences, advisories, sources
git config core.hooksPath .githooks                    # enable the Conventional Commits hook

# Examine your own files in the window, or as a command (--why explains each
# result in full)
cargo run --release -p fi-app
cargo run --release -p fi-cli -- --why <files or folders>
```

### Rules the code follows

- **Evidence, not certainty.** Every statement traces back to a measurement,
  and a false accusation is worse than a missed fake.
- **Damage is reported, never hidden.** Files are opened read-only.
- **No network** and no telemetry.
- **No `unsafe`**, and no `unwrap`, `expect` or `panic` outside tests.
- **TDD:** write the failing test first.
- **English** for all code, identifiers, comments, commits and docs.

## How it is built

The design is a binding [design spec](docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md). Each phase is split into
implementation plans in [`docs/superpowers/plans`](docs/superpowers/plans).
Each plan is executed task by task with test-driven development, reviewed by
a fresh reviewer, and reaches `master` through a pull request once CI is
green on every OS. Deviations and decisions are recorded as rulings.

## Roadmap

| Phase | Content | Status |
|---|---|---|
| 1. Is it genuine? | Lossy origin, upsampling, effective bits, FLAC integrity; calibration on recordings of proven origin; command line and window | done |
| 2. Integrity and albums | Clicks, dropouts and cuts; rip logs and checksums found next to the files, checked offline; album coherence | done |
| 3. Mastering | Dynamics, loudness, true peak, clipping, spectrum, phase, stereo, noise, DC offset | done |
| 4. Library and DSD | Library view with cache; DSD, WavPack, Monkey's Audio, Opus | built |
| 5. Version 1.0 | PNG and text export (built), eleven languages (built), installers (built), website and guide (built) | built |
| 6. Version 1.1 | Blind ABX test, lossy simulator | built |

There will be no release until the detectors have also been measured on several
artists, with classical, jazz, acoustic or vocal, electronic and pre-1980 recordings of
proven origin. See the
[release process](docs/technical/release-process.md).

## Documentation

- [User guide](docs/user/README.md), in English and Spanish
- [Technical documentation](docs/technical/README.md)
- [Design spec](docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md) and [implementation plans](docs/superpowers/plans)

## Sibling projects

- [Fauste Player](https://github.com/sanchezfauste/fauste-player): radio
  playout for the desktop, with several players, a cartwall and
  sample-accurate mixes.
- [Fauste Keys](https://github.com/sanchezfauste/fauste-keys): an arranger
  keyboard on your computer.

## Working with AI agents

The project is developed with Claude Code and the **superpowers** skills.
[`CLAUDE.md`](CLAUDE.md) is the canonical guide for agents (rules, commands,
invariants, workflow). [`AGENTS.md`](AGENTS.md) points other agents to it.

The repository's `.claude/` folder adds hooks (bash and `jq`: Rust files are
formatted on edit, release-managed files are protected, and names that must
not be published are kept out of commits) and a read-only agent that checks
the documentation against the diff.

Install the skills from the official plugin marketplace inside Claude Code
(`/plugin` → *superpowers*). Use them as follows:

| Situation | Skill | How |
|---|---|---|
| A new feature or phase | `superpowers:brainstorming` | Explore the idea, agree the design, update the spec |
| A spec is agreed | `superpowers:writing-plans` | Write `docs/superpowers/plans/<date>-<phase>-<plan>.md` with tasks, interfaces and a review focus |
| Implementing a plan | `superpowers:executing-plans` (inline) or `superpowers:subagent-driven-development` | Task by task, with a ledger in `.superpowers/sdd/` |
| Writing any code | `superpowers:test-driven-development` | Red, green, refactor; never skip the failing run |
| A bug or a failing test | `superpowers:systematic-debugging` | Find the cause before changing code |
| Before claiming done | `superpowers:verification-before-completion` | Run the checks and read the output |
| After a plan | `superpowers:requesting-code-review` | A fresh reviewer on the most capable model reviews the whole branch |
| Handling review findings | `superpowers:receiving-code-review` | Verify each finding, then fix it test-first |
| Finishing | `superpowers:finishing-a-development-branch` | Green suite, then merge or PR |
| Isolated work | `superpowers:using-git-worktrees` | One worktree per branch |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). A genuine recording reported as
suspicious is the most useful report there is.

## Security

See [SECURITY.md](SECURITY.md). The application makes no network connections
and sends no telemetry.

## Disclaimer

Fauste Audio Inspector and its documentation were developed with substantial
help from AI tools and may contain errors.

**A result is evidence, not proof.** The application describes what a signal
looks like; it cannot know who made a file, or why. Genuine recordings can
look unusual, and a careful copy of a lossy file can look normal. Do not rely
on a result alone to accuse a person or a seller, to ask for a refund or to
delete a file.

The program is provided "AS IS", without warranty of any kind, express or
implied, including the warranties of merchantability, fitness for a
particular purpose and non-infringement. You use it entirely at your own
risk. To the maximum extent permitted by applicable law, the author and the
contributors are not liable for any damages of any kind, whether direct,
indirect, incidental or consequential.

This notice summarises, and does not replace, sections 15 and 16 of the
[GNU General Public License](LICENSE) (disclaimer of warranty and limitation
of liability).

## Licence

Fauste Audio Inspector is free software, released under the
[GNU General Public License](LICENSE) version 3 or (at your option) any later
version (`GPL-3.0-or-later`). Copyright (C) 2026 Marc Sánchez Fauste.

[`NOTICE`](NOTICE) adds one term, under section 7(b) of the licence: anyone
who conveys the program, modified or not, must keep this attribution, with
its link, in the program's About window (or the equivalent screen that shows
credits to users):

> [Fauste Audio Inspector](https://github.com/sanchezfauste/fauste-audio-inspector) by Marc Sánchez Fauste

The name and the logo may be used freely. Third-party Rust libraries keep
their own licences.
