<p align="center">
  <img src="packaging/icons/128.png" alt="Fauste Audio Inspector icon" width="128" height="128">
</p>

<h1 align="center">Fauste Audio Inspector</h1>

<p align="center"><strong>Is this lossless file really lossless? See the evidence, explained in plain language.</strong></p>

<p align="center">
  <a href="https://github.com/sanchezfauste/fauste-audio-inspector/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sanchezfauste/fauste-audio-inspector/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licence: GPL-3.0-or-later" src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue.svg"></a>
  <img alt="Platforms: Linux, Windows, macOS" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
</p>

<p align="center">
  <a href="https://sanchezfauste.com/fauste-audio-inspector/"><strong>Website</strong></a>
  &middot;
  <a href="https://sanchezfauste.com/fauste-audio-inspector/guide/"><strong>User guide</strong></a>
  &middot;
  <a href="#build-from-source"><strong>Build from source</strong></a>
</p>

**Fauste Audio Inspector** is a desktop application for Linux, Windows and
macOS, written in Rust, that examines audio files and explains what their
signal shows. It is meant for people who care about their music collection
and are not audio engineers: first the result and the reasons for it, then
the graphs and the figures. Everything runs on your computer, and your files
are never modified.

The user guide is in English, with AI translations into Català, Deutsch, Español, Euskara, Français, Galego, Italiano, Nederlands, Polski and Português.

> **In development: there is nothing to install yet.** Built from source, the
> window and the command `fauste-inspect` already say whether files are damaged,
> whether they show a lossy origin and how they were mastered. The detectors have been
> [measured](docs/technical/calibration.md) on recordings by one artist only;
> see the [Roadmap](#roadmap).

> **Built with AI assistance, provided as is.** Fauste Audio Inspector, its
> documentation and its translations were developed with substantial help from
> AI tools. It comes without any warranty and you use it at your own risk: see
> the [Disclaimer](#disclaimer).

![Main screen](docs/images/main-screen.png)

The album in the picture does not exist: its sound was computed for it.

## Contents

[Features](#features) · [Platform support](#platform-support) · [Install](#install) · [Build from source](#build-from-source) · [Develop](#develop) · [How it is built](#how-it-is-built) · [Versioning and releases](#versioning-and-releases) · [Roadmap](#roadmap) · [Documentation](#documentation) · [Working with AI agents](#working-with-ai-agents) · [The Fauste family](#the-fauste-family) · [Contributing](#contributing) · [Security](#security) · [Disclaimer](#disclaimer) · [Licence](#licence)

## Features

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
  or next to another edition, and a blind test that counts. See
  [Comparing by ear](docs/user/compare-by-ear.md).
- **The pictures:** a spectrogram that marks where the evidence is, the loudness
  along the track and its average spectrum. Results are saved as a text report
  or as a picture.
- **Your collection:** whole folders at once, a list that is there the next
  time, results that are kept until a file changes, and filters for what needs
  attention.
- **The command `fauste-inspect`:** the same results in a terminal, with exit
  codes for scripts.
- **Eleven languages**, a window that works with the keyboard alone, and names
  for screen readers.

It never shows a "probability of being fake". That depends on how common
fakes are among your own files, which no program can know. It shows what it
measured, and how the same result behaved on recordings of proven origin.

## Platform support

| OS | Systems | Listening |
|---|---|---|
| Linux (x86-64, ARM64) | glibc 2.35 or newer (2022); X11, or Wayland through XWayland | ALSA |
| Windows 10/11 (x86-64) | OpenGL 2 or newer | WASAPI |
| macOS (Intel, Apple silicon) | | Core Audio |

A sound device is only needed for comparing by ear.

### Formats

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio and DSD (DSF and DSDIFF);
MP3, AAC (M4A), Ogg Vorbis and Opus are also read, to say what they are. Only
FLAC, WavPack and Monkey's Audio carry checksums of their audio, so only they
can be called intact: for the others the answer is "damaged" or "cannot be
verified". WavPack in hybrid mode, or with more than two channels, Monkey's Audio
with floating-point samples, and DSD compressed with DST are not supported.

## Install

There is no release yet. When there is one, its packages will be in
[Releases](https://github.com/sanchezfauste/fauste-audio-inspector/releases),
each with a `.sha256` next to it:

| Platform | Packages |
|---|---|
| Debian, Ubuntu | `fauste-audio-inspector-<version>-x86_64.deb` / `-aarch64.deb`: `sudo apt install ./fauste-audio-inspector-*.deb` |
| Fedora, openSUSE | `fauste-audio-inspector-<version>-x86_64.rpm` / `-aarch64.rpm`: `sudo dnf install ./fauste-audio-inspector-*.rpm` |
| Any Linux | `fauste-audio-inspector-<version>-x86_64.AppImage` / `-aarch64.AppImage` |
| Windows | `fauste-audio-inspector-<version>-x86_64.msi` |
| macOS | `fauste-audio-inspector-<version>-macos-universal.dmg` (Apple silicon and Intel) |
| All | Portable archives (`.tar.gz`, `.zip`) per target |

See the [getting started guide](docs/user/getting-started.md) for installing,
updating and removing each one, and for the first start of unsigned programs on
macOS and Windows.

## Build from source

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.98.1, edition 2024).
Install [rustup](https://rustup.rs); it picks the right version by itself.

### Linux

| Distribution | Packages |
|---|---|
| Debian, Ubuntu | `sudo apt install build-essential pkg-config libasound2-dev` |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel` |
| Arch | `sudo pacman -S base-devel pkgconf alsa-lib` |

The window system libraries (X11 or Wayland, `libxkbcommon`, OpenGL) are loaded
at run time. Any desktop has them. Minimal systems may need
`libxkbcommon-x11-0` and `libgl1` (or their equivalents).

### Windows

Install the **Visual Studio Build Tools** with the *Desktop development with
C++* workload (MSVC and the Windows SDK), then rustup. Use the default
`x86_64-pc-windows-msvc` toolchain.

### macOS

```sh
xcode-select --install
```

### Build and run

```sh
git clone https://github.com/sanchezfauste/fauste-audio-inspector.git
cd fauste-audio-inspector
cargo run --release -p fi-app                          # the window
cargo run --release -p fi-cli -- <files or folders>    # the command
```

`FAUSTE_INSPECTOR_HOME` keeps every file of the application in one folder
(portable mode). Without it, the locations of the system are used; see
[Data and privacy](docs/user/data-and-privacy.md).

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

In short:

- a file is read once, exactly as it is stored, and every detector sees it in
  that one pass;
- the detectors only measure; **pure rules** decide what the measurements mean,
  with a test for each rule;
- the thresholds come from recordings of known origin, never from settings;
- the texts are made from the result in one place, so that the window, the
  command and the reports say the same;
- the window hands all work to other threads and never waits for it.

Details are in the [technical documentation](docs/technical/README.md).

## Versioning and releases

- [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and
  [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)
  (`feat(analysis): …`, `fix(app): …`, `docs: …`).
- [release-please](https://github.com/googleapis/release-please) will keep a
  release PR that bumps the version and writes the changelog. It is switched
  off until the [condition for the first release](docs/technical/release-process.md)
  is met.
- Merging the release PR will tag `vX.Y.Z`, publish the GitHub release, and
  attach packages for Linux (x86-64, ARM64), Windows (x86-64) and macOS (Intel,
  Apple silicon), with checksums and third-party licence notices.

## Roadmap

| Phase | Content | Status |
|---|---|---|
| 1. Is it genuine? | Lossy origin, upsampling, effective bits, FLAC integrity; calibration on recordings of proven origin; command line and window | done |
| 2. Integrity and albums | Clicks, dropouts and cuts; rip logs and checksums found next to the files, checked offline; album coherence | done |
| 3. Mastering | Dynamics, loudness, true peak, clipping, spectrum, phase, stereo, noise, DC offset | done |
| 4. Library and DSD | Library view with cache; DSD, WavPack, Monkey's Audio, Opus | built |
| 5. Version 1.0 | PNG and text export, eleven languages, installers | built; not released |
| 6. Version 1.1 | Blind ABX test, lossy simulator | built |
| 7. Website and guide | Website on GitHub Pages with the downloads, privacy policy and user guide online (mdBook) in every interface language with AI translations, screenshots of every part from a scripted scene | built |

There will be no release until the detectors have also been measured on several
artists, with classical, jazz, acoustic or vocal, electronic and pre-1980 recordings of
proven origin. See the
[release process](docs/technical/release-process.md).

## Documentation

- [Website](https://sanchezfauste.com/fauste-audio-inspector/) and the [user guide online](https://sanchezfauste.com/fauste-audio-inspector/guide/)
- [User guide](docs/user/README.md) (the source of the online guide, which is also
  available in ten other languages, translated with AI)
- [Technical documentation](docs/technical/README.md)
- [Design spec](docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md) and [implementation plans](docs/superpowers/plans)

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

## The Fauste family

- [**Fauste Player**](https://github.com/sanchezfauste/fauste-player): radio playout for the desktop.
- [**Fauste Keys**](https://github.com/sanchezfauste/fauste-keys): an arranger keyboard for the desktop.
- [**Fauste Live**](https://github.com/sanchezfauste/fauste-live): sound cues for theatre, dance and events (no release yet).
- **Fauste Audio Inspector**: what an audio file really holds, explained.
- [**Fauste Core**](https://github.com/sanchezfauste/fauste-core): the audio libraries they share.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). A genuine recording reported as
suspicious is the most useful report there is.

## Security

See [SECURITY.md](SECURITY.md). The application makes no network connections
and sends no telemetry; the
[privacy policy](https://sanchezfauste.com/fauste-audio-inspector/privacy.html)
(`site/privacy.html`, with its texts in `site/locales`) says so.

## Disclaimer

Fauste Audio Inspector, its documentation and all its interface texts and
translations (English and Spanish included) were developed with substantial help
from AI tools and may contain errors.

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

A modified version may present it as "Based on Fauste Audio Inspector by Marc
Sánchez Fauste".

The name and the logo may be used freely.

Bundled third-party components keep their own licences:

- the Inter font: SIL Open Font License 1.1,
  [`OFL.txt`](crates/fi-app/assets/fonts/OFL.txt);
- the Phosphor icons: MIT,
  [`Phosphor-MIT.txt`](crates/fi-app/assets/licenses/Phosphor-MIT.txt);
- every library, LAME included: listed in `licenses/THIRD-PARTY.html` inside
  each release archive.
