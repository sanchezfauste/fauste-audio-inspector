# Phase 4: More Formats, DSD and the Library — Design

Extends the [design spec](2026-12-24-fauste-audio-inspector-design.md), §12. Rules, language and anti-goals of that document apply.

## 1. Intent

Someone with a real collection has DSD, WavPack, Monkey's Audio and Opus files as well as FLAC, and thousands of them. They want to examine all of it once, find what deserves attention, and come back another day without waiting again.

**Non-goals.** No tag editing, no playback, no moving or renaming of files. No multichannel WavPack, hybrid WavPack without its correction, or DST-compressed DSDIFF: they are named as not supported.

## 2. Approaches

| Question | Chosen | Instead of |
|---|---|---|
| DSD | Convert it to PCM at 88.2 or 96 kHz and use the same detectors | Detectors of its own on the one-bit signal: more to calibrate, and nothing to say it better |
| WavPack, Monkey's Audio | `wavicle` (MPL-2.0) and `ape-decoder` (MIT or Apache-2.0), one block at a time | Our own decoders; C libraries |
| Opus | A pure Rust decoder registered in symphonia, checked against ffmpeg | Leaving Opus out |
| Cache | One small file for each result, in the cache folder of the system | A database: more to migrate and repair for a lookup by one key |

## 3. Formats

`Decoder` keeps its interface. A file is known by its first bytes, never by its name, and a leading ID3v2 tag is skipped.

| Format | Integrity | Authenticity |
|---|---|---|
| **WavPack** | Each block has a sum of its samples: with all of them right, and none missing, it is intact | As FLAC |
| **Monkey's Audio** | The same, for each frame | As FLAC |
| **DSD** (DSF, DSDIFF) | No sum: missing audio is found, the rest cannot be verified | §4 |
| **Opus** | As the other lossy formats | It is lossy: not looked for |

A block that cannot be decoded is a gap with its position, and reading goes on with the next. A decoder that panics on a malformed file ends the reading as a fault.

## 4. DSD

- **Conversion:** by a factor that leaves 88.2 kHz (or 96 kHz for the 48 kHz family), flat to 36 kHz and at least 100 dB down from where it would alias. The tests measure its response.
- **What is said of it:** "DSD64 · 2.8 MHz". The noise that every DSD has above some 25 kHz is told in the limits, so that nobody takes it for a fault.
- **D4 on DSD:** a wall at the top of 44.1 or 48 kHz means that it was made from PCM. SACDs of known origin are not at hand, so it is never more than **suspicious**, and the text says that many genuine SACDs were made like that.
- **D1** as in any file above 48 kHz. **D5** has no meaning and is left out.
- **Loudness and DR** are those of the converted audio, with full scale at 100 % modulation, as other programs give them.

## 5. The library

- **The list is kept.** What was added is there when the application opens again, unless a setting says otherwise. Folders are read again, so new files appear and those that are gone disappear.
- **Results are kept.** Each is stored with the path (in its name, as a digest), the size and the time of the last change of the file, and the version of the analysis. If any of them changes, the file is analysed again. A stored result that cannot be read is as if it did not exist.
- **Finding things:** a box that filters by name, and a choice of what to show: everything, what needs attention (damaged, almost certain, suspicious, or an album that differs), what is worth a listen, and what was not assessed. With the number of each.
- **Settings:** keep the list; forget the stored results, with how much they take.
- **Privacy:** both are files on this computer. The names of the stored results do not show the paths. The list does hold them.
- **Command line:** the cache is not used: a command examines what it is told.

**Acceptance:** a folder of 10,000 tracks already analysed is shown with its results in less than 10 s, and the window answers all the time.

## 6. Plans

1. Formats and DSD.
2. The library and its cache.
