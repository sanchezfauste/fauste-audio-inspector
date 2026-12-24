# Phase 2: integrity and albums — design

- **Date:** 2026-12-24
- **Status:** Written under the maintainer's standing instruction to go on with the recommended option; open to correction
- **Extends:** [the main design](2026-12-24-fauste-audio-inspector-design.md), whose rules all apply. Where both speak, this one rules for Phase 2.

## 1. Purpose

Phase 1 says whether a file is whole **as a file**. Phase 2 answers two more questions:

1. **Does the audio itself show damage?** A file can be perfectly encoded from a bad rip.
2. **Is this album what its papers say?** A rip log or a checksum next to the files is only worth something if it matches **this** audio. A copied log is the classic way to dress up a bad rip.

**Exit criteria** (main design §12): damage is located by its time; a copied log that does not match its audio is noticed.

### Goals and anti-goals

- A match is computed from the audio, never read from a log.
- Everything is offline. A database result is what a file next to the audio recorded, and the text says so.
- **Anti-goal:** calling a genuine recording damaged. Electronic music clicks on purpose, and live albums are cut between tracks.
- **Anti-goal:** a missing log counting against an album.

## 2. Approaches

| Approach | Trade-off | Outcome |
|---|---|---|
| **1. Compute every checksum in the single pass, and compare afterwards** | A little work for each file, and nothing is decoded twice | **Chosen** |
| 2. Decode again when a log is found | Nothing for files without a log; twice the time for the others | Not chosen |
| 3. Read the log's own statement that it is accurate | Trivial, and worthless against a copied log | Discarded |

## 3. Papers next to the files (`fi-model::rip`, new crate `fi-album`)

`fi-album` groups the reports of a folder into an album, reads its papers and compares. It never writes. A paper is untrusted input: at most 4 MiB is read, in UTF-8, UTF-16 with its mark, or Latin-1.

| Paper | What is taken from it |
|---|---|
| Extraction log (`.log`) | CRC-32 of each track or of the whole disc; AccurateRip v1 and v2 sums, with their confidence |
| `.accurip` | AccurateRip v1 and v2 of each track, also with an offset; confidence; the CTDB result, as recorded |
| `.md5`, `.ffp`, `.sfv` | MD5 of the file, MD5 of the FLAC audio, CRC-32 of the file |

**Logs are read by their shape, not by their words**, because they come in the language of whoever made them: a line that ends in eight hexadecimal digits after the word `CRC`, and `[XXXXXXXX]` for AccurateRip. When a track has two CRC values (test and copy), the last one is the copy. One value for a whole log with many tracks is that of the disc.

### 3.1 Checksums computed for each track

Only for 44.1 kHz, 16 bits, stereo, without decoding faults:

- **CRC-32** of the PCM bytes, and the same without samples that are zero, which some logs use. The CRC of a disc is combined from those of its tracks, with the silence before the first one that the log states.
- **AccurateRip v1 and v2**, as if the track were first, in the middle, last, and the only one: which one applies is known only once the album is. Sums that skip 5 sectors at an end are kept apart.

Prototype: 130 of 130 tracks of 10 discs match their `.accurip` in both versions.

### 3.2 Results of an album

| Rule | Condition | Result |
|---|---|---|
| A1 | Every track matches the sums of a paper | `Matches` |
| A2 | Some tracks match, and one does not that is between two that do, or whose place is certain and which lasts what the log says | `Differs`, naming the tracks |
| A3 | No track matches, all could be compared, and they are as many as in the log | `OtherAudio`: "this log speaks of other audio" |
| A4 | A track is only on one side | It is named, and is not a difference; the others are still compared, and the album matches "in part". If none matches, `NotFound`, which is neutral |
| A5 | No paper, or none that can be read | `Nothing to compare with`. Neutral |
| A6 | `Matches`, and the paper records AccurateRip or CTDB confidence of 2 or more | adds "the paper records the same rip by *n* others" |

- Tracks are paired by their sums. Order, tags and names can be wrong, and a match by chance is one in thousands of millions.
- A folder with several logs: a track that one of them matches is not one that differs from another.
- A single CRC for the whole disc that is not that of the tracks together is `DiscDiffers`, which is neutral: pauses saved in another way are enough.
- Sums of whole files are told apart from sums of audio, because editing a tag changes them. They never give exit code 1.
- `Differs` is never "fake": a changed volume, a trimmed silence or another pressing also explain it, and the text says so.
- An album that matches is **a true copy of a disc**. It says nothing about how the disc was made: a lossy finding stays.
- AccurateRip sums of a paper are compared at offset 0 only in this phase.

## 4. Damage in the audio (`fi-analysis`)

New detectors, in the same single pass. Each gives positions, and **none changes the headline**: they are findings to listen to, below the result.

| Detector | Looks for | Not reported |
|---|---|---|
| D6 Dropout | A run of exact digital zeros in every channel, 1 to 500 ms long, whose neighbours on both sides are above −50 dBFS | Fades; silence at the ends; the pauses of a track mastered with digital silence (more than 8 such runs: said once, as a habit of the track) |
| D7 Stuck samples | The same value other than zero, below 80 % of the peak of the channel, for 32 samples or more, amid sound that is not flat itself. More than 8 are part of the music, like D6 |  Clipping (Phase 3) |
| D8 Click | A single sample far from what its neighbours predict, with the exact trace that leaves in them | Tracks with more than 12: they click on purpose |
| D9 Abrupt end | The last 10 ms above −30 dBFS with no fade | When the next track of the album starts at the same level: they were made to be played together |

Thresholds go into the versioned table and come from calibration: damage of known place and kind is inserted in the originals. **Acceptance:** at most 1 original in 100 with a finding of D6 to D8, and each such finding examined by hand. The limit is for both sets together: the held-out one alone is too small to tell 1 in 100 from 1 in 61, which is what D8 gives there. A detector that fails this does not ship.

## 5. Coherence of an album

Facts, without a verdict: tracks whose sample rate, bit depth or codec differ from the rest; tracks whose result about lossy origin differs from the rest (one lossy track among clean ones is worth a look); track numbers that are missing or repeated.

## 6. How it is shown

- **Window:** the row of a folder says the result of the album, and each of its tracks explains it under "Its album": what its papers say and whether they match, and what differs between tracks. The findings of §4 appear in a track under "Worth a listen", with `[Show]`.
- **Command line:** one more line for each folder that has papers or tracks unlike the rest, when all of its audio files were given; `--why` explains it. A paper that `Differs` gives exit code 1. The findings of §4 do not.
- Every text in `en-US` and `es-ES`.

## 7. Limits, said where they matter

Discs saved as one file with a cue sheet: only the CRC of the whole disc is compared. HTOA and data tracks are not known. A paper altered together with the audio cannot be noticed: the application does not verify the signature of a log, and says nothing about it.

## 8. Plans

1. Leftovers of Phase 1, checksums, papers and album rules, command line. 2. Damage detectors and their calibration. 3. Window.
