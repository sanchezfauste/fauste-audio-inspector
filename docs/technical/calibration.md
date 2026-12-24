# Calibration

How the detectors were measured, and how far the figures reach. This is
version 1 of the thresholds, of 24 December 2026.

> **What these figures do not show.** All the genuine recordings are of one
> musical style: 130 tracks from 10 albums released between 1994 and 2018.
> There is no classical, jazz, acoustic, electronic or pre-1980 music among
> them, and no genuine high-resolution recording. The detectors work on this
> material; nothing here proves that they are safe on every other. Spec §6.1
> asks for that variety before the first public release.

## Method

- **Genuine recordings.** CD rips in which every track matches AccurateRip or
  CTDB. A match proves that the rip equals the disc, not how the disc was made.
- **Two sets.** Whole albums: 5 (69 tracks) to choose the thresholds, and 5
  others (61 tracks) to judge them. The second set was analysed once, after
  the thresholds were fixed, and nothing in the detectors changed afterwards.
- **Versions.** Each track was analysed whole, and 27 versions were made from
  60 seconds in the middle of it. That is 1932 analyses for tuning and 1708 for
  judging.
- **Levels** are given as if every detector could be trusted (rule V9), since
  that is the question.
- **Intervals** (95 %) are computed by album, because the tracks of an album
  are alike. Five albums that all agree still leave a wide one: up to 45 % for
  a result that never appeared.

Encoders: ffmpeg 8.0.1 with its own AAC encoder, LAME 3.101, libopus 1.6.1 and
libvorbis 1.3.7. Rates were raised with soxr 0.1.3. Other encoders, such as
those of music shops, may leave other traces.

| Version | How it was made |
|---|---|
| `mp3-…`, `aac-…`, `opus-…` | At that many kbps; `mp3-v0` and `mp3-v2` with variable bitrate |
| `vorbis-q…` | At that quality |
| `…+trim` | The first 777 samples cut, which fits no block |
| `…+gain` | 2 dB quieter, with dither |
| `mp3-320-at-48000` | Coded at 48 kHz |
| `raised-…` | Raised to that rate with a steep filter, in 24 bits |
| `raised-96000-simple` | Raised with the short default filter of ffmpeg |
| `padded-24` | 16 bits stored as 24 |
| `filtered-…` | **Innocent:** a steep low-pass at that frequency and nothing else |

## Results on the held-out set

| Required (spec §6.3) | Target | Result |
|---|---|---|
| Genuine tracks reported almost certain | 0 | 0 of 61 |
| Genuine tracks reported suspicious of a lossy origin | at most 2 % | 0 of 61 |
| MP3 up to 192 kbps reported suspicious or higher | at least 95 % | 100 % |
| 16 bits padded to 24 | 100 % | 61 of 61 |

#### Lossy origin, held-out set

| Version | Tracks | Albums | Almost certain | Suspicious | No indications | Not assessed | Suspicious or more, 95 % interval | Errors |
|---|---|---|---|---|---|---|---|---|
| original | 61 | 5 | 0 (0 %) | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 to 45 % | 0 |
| mp3-128 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-192 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-256 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-v0 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-v2 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-128 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-192 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-256 | 61 | 5 | 1 (2 %) | 60 (98 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| opus-96 | 61 | 5 | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| opus-128 | 61 | 5 | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| opus-192 | 61 | 5 | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| vorbis-q5 | 61 | 5 | 60 (98 %) | 1 (2 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| vorbis-q8 | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-192+trim | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-192+gain | 61 | 5 | 60 (98 %) | 1 (2 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320+trim | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320+gain | 61 | 5 | 61 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-256+trim | 61 | 5 | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-256+gain | 61 | 5 | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320-at-48000 | 61 | 5 | 60 (98 %) | 1 (2 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| filtered-20000 | 61 | 5 | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| filtered-20500-at-48000 | 61 | 5 | 0 (0 %) | 19 (31 %) | 42 (69 %) | 0 (0 %) | 0 to 66 % | 0 |

#### Upsampling, held-out set

| Version | Tracks | Albums | Almost certain | Suspicious | No indications | Not assessed | Suspicious or more, 95 % interval | Errors |
|---|---|---|---|---|---|---|---|---|
| raised-96000 | 61 | 5 | 35 (57 %) | 26 (43 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| raised-192000 | 61 | 5 | 33 (54 %) | 28 (46 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| raised-96000-simple | 61 | 5 | 0 (0 %) | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 to 45 % | 0 |
| mp3-320-at-48000 | 61 | 5 | 0 (0 %) | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 to 45 % | 0 |
| filtered-20500-at-48000 | 61 | 5 | 0 (0 %) | 0 (0 %) | 61 (100 %) | 0 (0 %) | 0 to 45 % | 0 |

## What this means

- **MP3, AAC up to 192 kbps and Vorbis** are recognised, also after a cut or a
  change of volume with dither.
- **AAC at 256 kbps** stays suspicious: its framing shows, but there is no
  evidence of another kind, and rule V2 asks for both.
- **Opus** is only suspicious, for its cutoff. Its framing is not detected, so
  it is listed as not covered.
- **A steep low-pass at 20 kHz** makes a genuine recording suspicious in every
  track. The result says so among its innocent explanations. It never becomes
  almost certain.
- **Upsampling** is noticed when the filter was steep, and never when it was
  the short one. Without genuine high-resolution recordings to test it on,
  rule V9 keeps it at suspicious at most.

## Thresholds

The one changed in calibration is the lowest score that counts as codec framing
in a part, from 3.5 to 5.0. In the 69 tuning originals no alignment was shared
by three parts even at 3.5, and at 5.0 no more than one part of a track passes.
Every MP3, AAC and Vorbis version still shows its framing at 6.0. The other
thresholds stay as they were: no original was flagged, and every version they
are meant for was. All of them are in `crates/fi-analysis/src/thresholds.rs`.

The synthetic signals of the tests keep watch over the margin in CI
(`calibrated_detectors_keep_their_margins`).

## Results on the tuning set

In the first tuning run 179 analyses in a row failed because ffmpeg aborted;
the cause was not found. All of them succeeded when repeated, and the two later
runs had no error.

#### Lossy origin, tuning set

| Version | Tracks | Albums | Almost certain | Suspicious | No indications | Not assessed | Suspicious or more, 95 % interval | Errors |
|---|---|---|---|---|---|---|---|---|
| original | 69 | 5 | 0 (0 %) | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 to 45 % | 0 |
| mp3-128 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-192 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-256 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-v0 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-v2 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-128 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-192 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-256 | 69 | 5 | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| opus-96 | 69 | 5 | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| opus-128 | 69 | 5 | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| opus-192 | 69 | 5 | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| vorbis-q5 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| vorbis-q8 | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-192+trim | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-192+gain | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320+trim | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320+gain | 69 | 5 | 69 (100 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-256+trim | 69 | 5 | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| aac-256+gain | 69 | 5 | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| mp3-320-at-48000 | 69 | 5 | 67 (97 %) | 2 (3 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| filtered-20000 | 69 | 5 | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| filtered-20500-at-48000 | 69 | 5 | 0 (0 %) | 20 (29 %) | 49 (71 %) | 0 (0 %) | 0 to 67 % | 0 |

#### Upsampling, tuning set

| Version | Tracks | Albums | Almost certain | Suspicious | No indications | Not assessed | Suspicious or more, 95 % interval | Errors |
|---|---|---|---|---|---|---|---|---|
| raised-96000 | 69 | 5 | 48 (70 %) | 21 (30 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| raised-192000 | 69 | 5 | 53 (77 %) | 16 (23 %) | 0 (0 %) | 0 (0 %) | 55 to 100 % | 0 |
| raised-96000-simple | 69 | 5 | 0 (0 %) | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 to 45 % | 0 |
| mp3-320-at-48000 | 69 | 5 | 0 (0 %) | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 to 45 % | 0 |
| filtered-20500-at-48000 | 69 | 5 | 0 (0 %) | 0 (0 %) | 69 (100 %) | 0 (0 %) | 0 to 45 % | 0 |

## Repeating it

It needs `ffmpeg` with the encoders above and soxr. Write a list of your own
recordings, one per line, with tabs between the fields: album number, class
(`verified`, `free`, `synthetic` or `unknown`) and path. Even album numbers are
for tuning, odd ones are held out.

```sh
cargo run --release -p fi-calibration -- run list.tsv results.tsv --set tuning
cargo run --release -p fi-calibration -- summary results.tsv
```

An interrupted run goes on where it stopped. Results hold numbers, never names;
keep them and the list in `test-data/`, which git ignores.
