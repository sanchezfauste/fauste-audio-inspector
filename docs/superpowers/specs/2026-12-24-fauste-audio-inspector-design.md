# Fauste Audio Inspector — Design Spec

- **Date:** 2026-12-24
- **Status:** Approved; this document is the binding design
- **Name:** provisional
- **Scope of this document:** the product vision, the global architecture for every phase, the roadmap, and the full detail of **Phase 1**. Later phases get their own spec → plan → implementation cycle; only their boundaries are fixed here.

---

## 1. Purpose

Fauste Audio Inspector examines audio files and explains what their signal shows. It answers, in this order:

1. **Is this lossless file really lossless?** Or was it made from an MP3, an AAC or an Opus file, from a lower sample rate, or from fewer bits?
2. **Is it intact?**
3. **How was it mastered?** (Phase 3)

The reference user loves music, owns good equipment and keeps a FLAC collection, but is **not an audio engineer**. On getting a new album they want to know whether it is genuine before keeping it, and to study it the way an expert would, with the application interpreting the evidence for them. The tool is public, so its answers must make sense to someone who knows nothing about how it works.

It is a sibling of [Fauste Player](https://github.com/sanchezfauste/fauste-player) and [Fauste Keys](https://github.com/sanchezfauste/fauste-keys): same method, documentation, conventions and visual identity.

### Goals

- Linux, Windows and macOS from one Rust codebase.
- **Objective:** every statement traces back to a measurement the user can see.
- **Avoid false accusations.** Missing a fake is better than condemning a genuine file.
- **Plain language first:** the result and its reasons, then the graphs and figures one click away.
- **Local and read-only:** no network, no telemetry, originals never modified.

### Non-goals

- Editing, repairing, converting or "enhancing" audio.
- An overall score, or a "well mastered" mark.
- Downloading music, or judging where a file came from legally.
- Playback, besides the passages of the [listening test](2026-12-25-phase6-listening-design.md).

### Anti-goals (a failure even if it technically works)

- A genuine recording reported as almost certainly lossy.
- "No indications" read as "certified genuine".
- A percentage that looks scientific and has no measurement behind it.
- A result a non-expert cannot understand or act on.

### 1.1 Language rule

Code, identifiers, comments, docs, specs, plans and commit messages are in **English**. The maintainer is answered in the language they write in.

UI and command-line strings are Fluent messages: `locales/en-US/main.ftl` is the source and every other language is written with every change. Spanish ships in Phase 1; the other nine languages of Fauste Player arrive in Phase 5. A test fails if a locale lacks a key or uses an unknown one.

### 1.2 Product names

The siblings never name other products. Here some names are facts the user needs, so the rule is adapted:

- **Allowed:** codecs, containers and formats (MP3, AAC, Opus, FLAC…); the encoders used in calibration, in the calibration documents; AccurateRip, CTDB and the rip-log formats the application reads.
- **Not allowed:** other audio analysis or inspection applications, anywhere. Describe behaviour in its own terms.

### 1.3 Glossary

| Concept | Code term | UI term (en-US) |
|---|---|---|
| One thing the application checks | `Question` | (the question itself) |
| One measurement that bears on a question | `Evidence` | Evidence |
| The answer to a question | `Verdict` | Result |
| The audio went through a lossy codec at some point | `LossyOrigin` | Lossy origin |
| The sample rate was raised after the fact | `Upsampled` | Upsampled |
| Bits that carry information | `effective_bits` | Effective bits |
| Highest frequency with content | `cutoff_hz` | Cutoff frequency |
| Alignment of a codec's transform blocks | `framing` | Codec framing |

The UI says "lossy origin", not "fake": a record label can publish a genuine release made from a lossy source, and the signal cannot tell who did it.

---

## 2. Approaches considered

| Approach | Trade-off | Outcome |
|---|---|---|
| **1. Engine, command line and a simple window in Phase 1** | Usable at once and tests the explanations early; a longer first phase | **Chosen by the maintainer** |
| 2. Engine and command line first, window in Phase 2 | Measures reliability sooner; text only, with no view of the evidence | Not chosen |
| 3. A trained classifier | Needs a large, varied corpus of proven origin, and explains its answers poorly | Discarded |

Within approach 1 the order is fixed: engine, then calibration, then window. The window is not built on a detector whose reliability is unknown.

---

## 3. Architecture

### 3.1 Cargo workspace

| Crate | Responsibility |
|---|---|
| `fi-model` | Pure domain: questions, evidence, verdict rules (§4), reports, `Config`. No I/O, no threads. |
| `fi-decode` | Exact decoding on symphonia: every channel, original integer samples, faults reported with their position. |
| `fi-dsp` | Pure signal processing: windows, spectra, MDCT. |
| `fi-analysis` | The detectors (§5), the single-pass analysis, spectrogram data, the job pool with cancellation. The library's public entry point. |
| `fi-text` | Fluent messages and the conversion of a report into sentences, shared by both front ends. |
| `fi-listen` | Comparing by ear: the passages, the simulator, the blind test, the sound device. |
| `fi-cli` | The `fauste-inspect` binary. |
| `fi-app` | The egui application, the `fauste-audio-inspector` binary. |
| `fi-calibration` | Developer tool: builds the lossy and hi-res variants, measures detectors. Never shipped. |

Dependencies point one way: `{fi-app, fi-cli} → fi-text → fi-analysis`; `{fi-app, fi-cli, fi-calibration} → fi-analysis → {fi-decode, fi-dsp, fi-model}`.

### 3.2 Why not Fauste Player's decoder

`fp-decode` is built for playback: it downmixes to stereo `f32`, skips corrupt packets and replaces invalid samples by silence. An inspector must see exactly those things. `fi-decode` is therefore new, and:

- delivers integer PCM as `i32` with its bit depth, and float PCM as `f32`;
- keeps all channels, in file order;
- reports each skipped packet, gap, truncation and non-finite sample;
- asks symphonia to verify the FLAC MD5.

### 3.3 Sharing code between the siblings

Phase 1 **copies and adapts** what fits (theme, fonts, i18n, logging, crash reports, CI and release scripts). Each copied file names its origin. The projects share author and licence, so this is allowed.

A shared repository of crates is the better long-term home for `fp-dsp`, the theme and i18n, but it would mean changing Fauste Player and allowing git sources in `deny.toml`. It is proposed again in Phase 3, when loudness and true peak are needed. Fauste Player is not modified by this project.

**Amended 2026-12-25.** That repository exists: [Fauste Core](https://github.com/sanchezfauste/fauste-core), with the audio output, the decoding for playback and the signal processing that Fauste Player and Fauste Live use. This project does not use it yet. `fi-decode` stays its own, for the reasons of §3.2.

### 3.4 Dependencies

Versions and licences checked on 2026-12-24; all fit `GPL-3.0-or-later`.

| Crate | Version | Licence | Use |
|---|---|---|---|
| symphonia | 0.6.1 | MPL-2.0 | Decoding, tags, FLAC MD5 |
| realfft | 3.5.1 | MIT | Spectra and MDCT |
| rayon | 1.12.0 | MIT OR Apache-2.0 | Job pool |
| eframe, egui | 0.38 | MIT OR Apache-2.0 | GUI, as in the siblings |
| clap | 4.6.10 | MIT OR Apache-2.0 | Command line |
| ebur128 | 0.1.11 | MIT | Phase 3: LUFS, LRA, true peak |
| cpal | 0.18.2 | Apache-2.0 | Phase 6: the sound device |
| rubato | 5.1.1 | MIT | Phase 6: changing the rate of a passage |
| mp3lame-encoder | 0.3.0 | LGPL-3.0 | Phase 6: the simulator, with LAME in C |

Fluent, tracing, serde and the test tools follow Fauste Player. `chrono` is avoided: Fauste Player's `deny.toml` records it as unmaintained.

### 3.5 Threads and memory

- The UI thread never decodes, scans folders or waits. It sends requests and reads snapshots.
- Each track is one job. Jobs run in a pool, by default one thread fewer than the available cores, and can be cancelled between blocks.
- A track is decoded **once** and streamed through all detectors. Memory does not grow with the length of the file.
- A panic in a job becomes "could not be analysed" for that track; the others continue.

---

## 4. Verdict rules (normative)

These rules are pure functions in `fi-model`, with at least one test per rule named after it (`v1_…`).

### 4.1 Questions and levels

Phase 1 answers three questions about authenticity: **lossy origin**, **upsampled** and **effective bits**. Each gets one level:

| Level | UI text | Meaning |
|---|---|---|
| `NoIndications` | No indications | Nothing found by the checks that ran |
| `Suspicious` | Suspicious | Something unusual, with plausible innocent explanations |
| `AlmostCertain` | Lossy almost certain / Upsampling almost certain | Independent evidence agrees |
| `NotAssessed` | Not assessed | The check could not run; the reason is given |

Effective bits is an exact count, so its result is stated as a fact ("16 of 24 bits carry information").

Integrity is reported apart: **Intact**, **Damaged** or **Cannot be verified**.

### 4.2 Rules

- **V1** A cutoff frequency alone never goes beyond `Suspicious`. A gradual roll-off is not evidence at all.
- **V2** `AlmostCertain` lossy origin needs both: codec framing (D2) at one consistent alignment in several separate parts of the track, **and** evidence of a different kind (D1 or D3).
- **V3** Codec framing alone is `Suspicious`.
- **V4** `AlmostCertain` upsampling needs a steep wall at the Nyquist frequency of a lower standard rate **and** nothing but noise floor above it, in every part that can be assessed. One of the two alone is at most `Suspicious`.
- **V5** Integrity never changes an authenticity result, or the reverse.
- **V6** Evidence carries time ranges. If only part of a track shows it, the result says which part.
- **V7** A file in a lossy format is lossy by definition: lossy origin is `NotAssessed`, with that reason.
- **V8** Too little usable signal (very short, silent or nearly so) gives `NotAssessed`, never `NoIndications`.
- **V9** A detector may contribute to `AlmostCertain` only if its calibration (§6) shows no false `AlmostCertain` on the held-out genuine tracks.
- **V10** `NoIndications` always comes with what it cannot rule out, such as a high-bitrate lossy source.
- **V11** The track's headline is its most serious result, in this order: Damaged, `AlmostCertain`, `Suspicious`, `NotAssessed`, `NoIndications`. Unused low bits count as `Suspicious`. "Cannot be verified" never becomes the headline. An album has no combined verdict, only counts.

### 4.3 Percentages

The application **does not show a "probability of being fake"**. That figure depends on how common fakes are among the user's own files, which the application cannot know, so any number would be invented.

It shows percentages and counts that are measured:

- how much of the assessed audio carries the evidence ("in 97 % of the parts analysed");
- how the same result behaved in calibration ("0 of 210 genuine tracks, from 24 albums, gave this result"; example figures).

Counts are shown with their total, so a small sample looks small.

### 4.4 What every result explains

1. **What was found**, in one sentence without jargon.
2. **The evidence**, with its place in the track and on the spectrogram.
3. **What else could explain it** (§5 lists the cases).
4. **What you can do**, for example compare with another edition. Never "delete it".

---

## 5. Detectors (Phase 1)

Exact thresholds and window sizes are set by calibration and recorded in `docs/technical/calibration.md`. They live in one versioned table in the code, **not** in `Config`: a user-tuned threshold would make the calibration figures false. This is a deliberate exception to the siblings' "everything is configurable" rule.

| Id | Measures | Evidence | Innocent explanations |
|---|---|---|---|
| **D1 Cutoff** | Averaged spectrum per part: highest frequency with content, steepness, stability over time | A steep, constant wall | Mastering low-pass, old recordings, broadcast or 32 kHz sources, noise reduction |
| **D2 Codec framing** | Applies the codec's own transform at every possible alignment and looks for one where the coefficients show quantisation | One alignment stands out from all others, consistently | A genuine release made from a lossy master; one legitimate lossy sample or stem in the mix |
| **D3 Band holes** | High-frequency bands that switch off and on in block-sized steps | Repeated, sharply bounded holes | Noise gates, aggressive noise reduction, very sparse synthetic music |
| **D4 Upsampling** | For 48 kHz and above: a wall at a lower rate's Nyquist, and the level above it | Wall plus empty band | Recorded or mastered at the lower rate; sources with no ultrasonic content |
| **D5 Effective bits** | Lowest bit ever used, over all samples of each channel | Low bits always zero | A 16-bit master delivered in a 24-bit file |

Notes:

- **D2 coverage.** MP3 and AAC are the target. Vorbis and Opus are attempted; a family that does not pass calibration is listed as "not covered" rather than shipped weak. Opus works at 48 kHz, so a 44.1 kHz FLAC made from it has been resampled, which is expected to hide its framing.
- **D4** must not take the rising ultrasonic noise of audio converted from DSD for real content or for a fault.
- **D5** cannot see padding hidden by later gain or dither, and says so.

### 5.1 Integrity in Phase 1

- FLAC: stored MD5 against the decoded audio, and frame checksums. A file with no stored MD5 is "Cannot be verified".
- Every format: decoding errors, truncation and non-finite samples, with their position when known.
- Intact means "identical to what was encoded". The text says that a fake can be perfectly intact.

### 5.2 Formats

Phase 1 reads what symphonia decodes: FLAC, ALAC, WAV, AIFF, CAF, MP3, AAC and Vorbis. Authenticity applies to the lossless ones. WavPack, Monkey's Audio, Opus and DSD arrive in Phase 4. Unsupported files are listed as such, never silently skipped.

---

## 6. Calibration

### 6.1 Reference audio

Every calibration track has a declared origin class:

| Class | Meaning | Counts as genuine |
|---|---|---|
| `verified` | CD rip whose log matches an independent database (CTDB or AccurateRip) | Yes |
| `free` | Freely licensed music published as lossless by its author | Yes, reported separately |
| `synthetic` | Generated signals | Yes, reported separately |
| `unknown` | Anything else | **No**; only for exploration |

A database match proves that the rip equals the CD, not how the CD was made, so a flagged `verified` track is examined by hand and documented, never quietly removed.

The first `verified` tracks available cover little stylistic ground. Before the first public release the genuine set must cover several artists and also include classical, jazz, acoustic or vocal, electronic, and pre-1980 recordings.

Audio stays in a git-ignored folder. The repository holds only synthetic signals, freely licensed fixtures with their licence, and aggregate results without track names.

### 6.2 Variants

From genuine tracks, `fi-calibration` produces:

- **MP3:** 128, 192, 256 and 320 kbps, V0 and V2;
- **AAC:** 128, 192 and 256 kbps;
- **Opus:** 96, 128 and 192 kbps; **Vorbis:** q5 and q8;
- **false hi-res:** 44.1 kHz raised to 96 and 192 kHz; 16 bits padded to 24;
- **disguises:** start trimmed by an arbitrary number of samples, gain changed, dither added.

Encoder names, versions and options are recorded with the results.

### 6.3 Method and acceptance

Albums are split into a **tuning** set and a **held-out** set; no album is in both. Thresholds are chosen on the first and judged on the second.

| Measure, on the held-out set | Required |
|---|---|
| Genuine tracks reported `AlmostCertain` | 0 |
| Genuine tracks reported `Suspicious` for lossy origin | at most 2 % |
| MP3 up to 192 kbps reported `Suspicious` or higher | at least 95 % |
| 16-bit audio padded to 24 bits, without gain or dither | 100 % |
| Everything else in §6.2 | measured and published, no minimum |

If a target is missed, the application claims less: the detector is limited or removed. Thresholds are never adjusted to the held-out set. The results document gives false positives and negatives per codec and bitrate, with 95 % intervals computed per album, since tracks of one album are not independent.

---

## 7. Command line (`fauste-inspect`)

```text
$ fauste-inspect ~/Downloads/Album
01 First Song.flac    No indications            Intact
02 Second Song.flac   Lossy almost certain      Intact
   Sound stops abruptly at 16.0 kHz in 97 % of the parts analysed.
   MP3 framing found at the same alignment throughout the track.
```

- Accepts files and folders, recursively. `--why` prints the full explanation (§4.4) and `--lang` sets the language.
- Exit code: `0` nothing found, `1` at least one suspicious, almost certain or damaged track, `2` a file could not be analysed or the arguments are wrong. `2` wins over `1`.
- Machine-readable output (JSON) is left for after 1.1.

---

## 8. Window (`fi-app`)

egui with the Nocturne theme of Fauste Player: dark, square corners, violet accent, Inter and Phosphor. The application has its own icon.

```text
┌──────────────────────────────────────────────────────────────────────┐
│ + Add files   + Add folder                     12 of 12     ⓘ   ⚙   │
├───────────────────────────┬──────────────────────────────────────────┤
│ Album                     │ Second Song              FLAC 44.1 / 16  │
│ ✓ 01 First Song           │ ⛔ LOSSY ALMOST CERTAIN                   │
│   No indications          │ This file was very probably made from    │
│ ⛔ 02 Second Song          │ an MP3.                                  │
│   Lossy almost certain    │                                          │
│ ⚠ 03 Third Song           │ Why?                                     │
│   Suspicious              │ • Sound stops at 16.0 kHz      [show]    │
│ ✓ 04 Fourth Song          │ • MP3 framing, whole track     [show]    │
│   No indications          │ What else could explain it? ▸            │
│                           │ What can I do? ▸       All figures ▸     │
│                           │ ┌──────────────────────────────────────┐ │
│                           │ │ 22k                                  │ │
│                           │ │ 16k ┄┄┄┄┄┄┄┄ cutoff ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄ │ │
│                           │ │     ▓▓▒▓▓▒▒▓▓▓▒▓▓▒▓▓▓▒▒▓▓▒▓▓▓▒▓▓▒▓▓ │ │
│                           │ └──────────────────────────────────────┘ │
└───────────────────────────┴──────────────────────────────────────────┘
```

- **Adding:** drag files or folders, or use the buttons. Analysis starts at once and results appear as they finish, with progress and Cancel.
- **List:** disk order, grouped by folder. Each row has an icon **and** words, never colour alone. Removing a row affects only the list.
- **Why?:** the four parts of §4.4. `[show]` moves the spectrogram to the evidence and marks it.
- **Terms:** each technical term has a short explanation on hover and by keyboard focus.
- **Spectrogram:** linear frequency axis, time axis, dBFS legend, perceptually uniform colours, zoom and pan in both axes, a readout under the pointer, one view per channel or their average. It is computed in the background when a track is chosen, and again for a zoomed region: keeping one for every track of a large collection would take gigabytes.
- **Results last for the session.** The cache and library view arrive in Phase 4.
- **Settings:** language, analysis threads, spectrogram range. Stored leniently in one file; `FAUSTE_INSPECTOR_HOME` moves all application data to one folder.
- **About:** author attribution with its link, licence, disclaimer and third-party notices.

---

## 9. Errors, security and privacy

- Files are opened read-only. Nothing is written outside the application's own folders. A test checks that analysing a file leaves its content and modification time unchanged.
- Audio files and tags are untrusted input: size limits, no panics, and fuzzing of `fi-decode`.
- No network access of any kind. An optional online lookup would need its own spec, be off by default and, for AccurateRip, have its maintainers' prior agreement.
- Logs stay on the machine and rotate. They contain file paths, and the bug-report template says so.
- `unsafe_code` is forbidden; `unwrap`, `expect` and `panic` are denied outside tests; `fi-decode`, `fi-dsp` and `fi-analysis` deny `clippy::indexing_slicing`.

---

## 10. Testing

- **Rules:** one test per V rule, plus property tests: adding evidence never lowers a level, and no combination without D2 reaches `AlmostCertain` lossy origin.
- **Detectors:** synthetic signals with known answers, including adversarial genuine ones (steep low-pass, pure tones, silence, noise, natural roll-off).
- **Decoding:** bit-exact comparison with generated files; corrupted, truncated and MD5-less FLAC.
- **Calibration:** opt-in and local, `#[ignore]` in the suite, never in CI. A small synthetic subset runs in CI to catch regressions.
- **UI:** `egui_kittest`, as in Fauste Player.
- **Speed:** a 12-track CD album in under 60 s on a four-core desktop. This is a target, not yet measured.

---

## 11. Workflow and repository

The same as Fauste Player: superpowers skills, plans in `docs/superpowers/plans/YYYY-MM-DD-phaseN-planM-<topic>.md`, TDD, a fresh review at the end of each plan, Conventional Commits, SemVer, release-please, and every change through a pull request to `master` with CI green on the three systems.

- **Repository files:** the same set (`CLAUDE.md`, `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `NOTICE`, templates, hooks, `docs-sync-checker`). The real-time rules and reviewer are left out until there is playback.
- **Licence:** `GPL-3.0-or-later` with the section 7(b) attribution term, naming Fauste Audio Inspector.
- **GitHub settings:** those of Fauste Player. The required checks are switched on with the first CI workflow, once their names exist.
- **Links between projects:** the README has a "Sibling projects" section. The matching links in the other repositories are proposed there separately.

---

## 12. Roadmap

| Phase | Content | Exit criteria |
|---|---|---|
| **1. Is it genuine?** | This document: engine, calibration, command line, window, FLAC integrity, CI, portable archives | §6.3 met; a non-expert can say what a result means and what to do next |
| **2. Integrity and albums** | Clicks, dropouts, cuts; rip logs, and AccurateRip and CTDB data already next to the files, checked offline against the audio; album coherence | Damage located by time; a copied log that does not match its audio is noticed |
| **3. Mastering** | DR, LUFS, LRA, PLR, true peak, clipping, average spectrum, phase, stereo, noise, DC offset | Loudness matches the EBU test signals; findings carry their time |
| **4. Library and DSD** | Library view with cache; DSD spectrogram and signs of PCM origin; WavPack, Monkey's Audio, Opus | A large collection reopens without being analysed again |
| **5. 1.0** | PNG export and text report, installers, website and guide, remaining languages | **Version 1.0** |
| **6. 1.1** | Blind ABX test, lossy simulator ([design](2026-12-25-phase6-listening-design.md)) | |
| **7. Website and guide** | The website, the guide and the README made as those of Fauste Player ([design](2026-12-25-phase7-sibling-site-design.md)) | The site is live in every language of the window |
| **Later** | Comparing editions, probable origin, JSON and custom rules, watched folders, Fauste Player integration | |

Phase 1 is split into plans in this order: foundation and decoding; detectors and rules; calibration; command line and texts; window.

---

## 13. Open risks

- **Codec framing is research.** High bitrates leave few traces, and resampling or later processing can erase them. If D2 fails calibration, Phase 1 ships without `AlmostCertain` for lossy origin rather than with an unreliable one.
- **Narrow reference audio** can hide false positives in quiet, old or acoustic music. §6.1 sets the minimum variety before a public release.
- **Damaged FLAC frames** may be skipped inside symphonia without an error. The MD5 still catches the damage; locating it may need our own frame check.
- **egui textures** may limit the size of a zoomed spectrogram; it is drawn in tiles if needed.
