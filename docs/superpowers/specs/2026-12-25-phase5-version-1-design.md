# Phase 5 — Version 1.0: design

Status: **Approved** (2026-12-25). The maintainer asked for all that is left with the recommended option each time; the choices are in §2.

## 1. What it adds

The program becomes something that a person who does not program can find, install, read in their language, and use to show somebody else what it found:

1. **Saving a result:** a text report of a track or of an album, and a picture (PNG) of its spectrogram with the result.
2. **Languages:** the nine that Fauste Player has and this one lacks: Catalan, Basque, Galician, French, German, Italian, Dutch, Polish and Portuguese.
3. **Installers:** `.deb`, `.rpm` and AppImage for Linux, `.msi` for Windows and a universal `.dmg` for macOS, besides the portable archives.
4. **A website** with the guide.

**Goal:** a person installs it with what their system expects, and shares a result that says as much, and as carefully, as the window does.

**Not in this phase:** JSON, custom rules, stores, signed installers (they need certificates that only the maintainer can buy).

**Nothing is published by this phase.** Releases wait for a decision of the maintainer: the file `.release-please-manifest.json`. Until it exists the workflows build and check, and publish nothing. (The website waited too, until the maintainer asked for it: see [Phase 7](2026-12-25-phase7-sibling-site-design.md).)

## 2. Approaches considered

- **Picture: a capture of the window.** Easy, but its size, its language of icons and what is open depend on the moment, and it needs a screen. Rejected.
- **Picture: drawn apart, at a fixed size** ← chosen. The same file gives the same picture, and it is tested without a screen.
- **Report: Markdown or HTML.** More to look at, but it does not paste everywhere. **Plain text** ← chosen: the one of `fauste-inspect --why`, so that both say the same.
- **Website: a generator with templates**, or **static pages from a small script** ← chosen, as in Fauste Player: no dependency, and links that a check follows.

## 3. Saving a result

- The result of a track has a button **Save** with: *Report of this track*, *Report of its album* (when the folder is one) and *Picture*.
- The system asks where. The name offered is that of the file or folder. The program always writes a `.txt` or a `.png`, adding the ending if it is missing, so that **no choice can write over audio**.
- The report has the name (never the path), the result, all the sections that the window shows, the figures, and a last line with the version of the program. It keeps the limits and the reasons for doubt: a report without them would be an accusation.
- The picture is 1600 × 900: name, format, result, integrity and the usual mastering figures above; the spectrogram of the whole track with its scales; and below, the line *"Evidence, not proof"* in the language of the window, with the name and version of the program.
- Saving never blocks the window. It says where it saved, or why it could not. A window that closes waits for what it is writing, a minute at most.
- A picture is refused when the file is no longer the one that was analysed: the result of one over the sound of another would be false.

**Acceptance:** every section that the command writes with `--why` is in the report, word for word. The picture has every text inside it in every language, also with very long names.

## 4. Languages

- One file each, `locales/<tag>/main.ftl`: `ca-ES`, `eu-ES`, `gl-ES`, `fr-FR`, `de-DE`, `it-IT`, `nl-NL`, `pl-PL`, `pt-PT`.
- The existing tests hold for all: the same messages and variables, no forbidden words (with those of each language), and texts that fit in the smallest window.
- Plurals use the categories that each language has (Polish has more than two).
- They are written by a machine and not yet read by native speakers. The guide says so and invites corrections.
- The guide: see [Phase 7](2026-12-25-phase7-sibling-site-design.md).

## 5. Installers

| System | Package | Built by |
|---|---|---|
| Linux x86_64 and aarch64 | `.deb`, `.rpm`, AppImage | `cargo-deb`, `cargo-generate-rpm`, `appimagetool` |
| Windows x86_64 | `.msi`, for the person alone, without administrator rights | WiX |
| macOS | universal `.dmg` | `lipo`, `hdiutil` |

- Each installs the window with its icon in the menu, the command `fauste-inspect` in the path where the system has one, and the licences.
- They offer to **open** audio files with the program, and on Windows folders too, and never make it the default one. Not folders on Linux, where a desktop without a choice of its own takes whatever offers itself; nor anything on macOS, where the window toolkit is not told what the system opens.
- They are not signed. The guide says what the system will show and what to do.
- A pull request that touches the packaging builds all of them and tries them: installed, `fauste-inspect` reads a file, and the window opens where there is a screen to try it on.

## 6. Website

> Replaced by [Phase 7](2026-12-25-phase7-sibling-site-design.md).

- One page that says what it does and what it does not, pictures made with synthetic audio, the downloads, and the guide in both languages. It links to Fauste Player and Fauste Keys.
- No cookies, no counters, nothing loaded from other places.
- In English and Spanish, chosen by the browser and changed by hand.
- A pull request builds it and checks its links. It is deployed only when releases are switched on.

## 7. Plans

1. Saving a result.
2. Languages.
3. Installers.
4. Website and guide.
