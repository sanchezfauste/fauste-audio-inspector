# Phase 5, plan 3: Installers — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** a package for each system that installs the window, the command and the licences, built and tried on every pull request that touches it.

**Architecture:** `scripts/package-release.sh` builds the programs and gathers what goes with them, as before. Each installer takes everything from that folder, so all ship the same. The files that describe the program to a system live in `packaging/`.

**Tech Stack:** cargo-deb, cargo-generate-rpm, appimagetool, WiX 3, hdiutil. No new library.

**Spec:** `docs/superpowers/specs/2026-12-25-phase5-version-1-design.md` §5.

## Global Constraints

- Nothing is published: the workflow attaches files only when it is called with the tag of a release.
- Windows installs for the person alone, without administrator rights.
- Nothing makes the program the default one for a kind of file.
- Not signed, and it is said.
- Tools that are downloaded have a fixed version and a checksum.
- No private data in a package: the maintainer's address is the public one of GitHub.

## Review Focus

- An update over an older version, and a removal: nothing of the program stays, and what the person saved does.
- A path or a user name with spaces or letters outside ASCII.
- The notices of the libraries: the window has to find them where each package puts them.
- A Linux without the libraries that the window loads as it starts.
- A pre-release version, such as `1.0.0-rc.1`, in each format.

---

### Task 1: What every package needs

- [ ] `notices_are_found_where_each_package_puts_them` in `fi-app` (beside the program; `../share/doc/fauste-audio-inspector`; `../Resources`), seen failing; `paths::notices_of(exe)`.
- [ ] `packaging/icons` rendered from `crates/fi-app/assets/icon.svg` by `scripts/package/icons.sh`.
- [ ] `packages_offer_the_formats_that_are_read` in `fi-app`: the installer of Windows and the desktop entry have the endings and types of what is supported.
- [ ] `feat(app): find the notices in every package`

### Task 2: Linux

- [ ] Desktop entry, metainfo, metadata for `.deb` and `.rpm`, `scripts/package/linux.sh`, and `scripts/package/try-linux.sh`: installs it, `fauste-inspect` reads a file, the window opens on a virtual screen, and removing it leaves nothing.
- [ ] `build: make Linux packages`

### Task 3: Windows and macOS

- [ ] `packaging/windows/main.wxs`, `scripts/package/windows.sh` and `try-windows.sh`; `packaging/macos/Info.plist`, `scripts/package/macos.sh` and `try-macos.sh`.
- [ ] `build: make installers for Windows and macOS`

### Task 4: The workflow and the documents

- [ ] `release-build.yml`: every system builds and tries its packages; the note on unsigned installers goes into the release.
- [ ] `docs/technical/release-process.md`, README, both guides (how to install, what the system will show, how to remove it), `CLAUDE.md`.
- [ ] `ci: build and try the installers`
