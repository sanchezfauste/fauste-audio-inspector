# Calibration

How the detectors were measured, and how far the figures reach. This is
version 1 of the thresholds, of 24 December 2026.

> **What these figures do not show.** All the genuine recordings are
> **by one artist**: 130 tracks from 10 albums released between 1994 and 2018.
> There is no classical, jazz, acoustic, electronic or pre-1980 music among
> them. All are at 44.1 kHz and 16 bits: no genuine recording at 48 kHz or in
> high resolution was tested. The detectors work on this material; nothing here
> proves that they are safe on every other. Spec §6.1 asks for several artists
> and that variety before the first public release.

## Method

- **Genuine recordings.** CD rips in which every track matches AccurateRip or
  CTDB. A match proves that the rip equals the disc, not how the disc was made.
- **Two sets.** Whole albums: 5 (69 tracks) to choose the thresholds, and 5
  others (61 tracks) to judge them. The second set was analysed once, after
  the thresholds were fixed, and nothing in the detectors changed afterwards.
  The sets are less independent than two sets should be: the artist is the
  same, and 17 titles appear in both, mostly in other performances.
- **Versions.** Each track was analysed whole, and 27 versions were made from
  60 seconds in the middle of it. That is 1932 analyses for tuning and 1708 for
  judging.
- **Levels** are given as if every detector could be trusted (rule V9), since
  that is the question.
- **Intervals** (95 %) are computed by album, because the tracks of an album
  are alike. Five albums that all agree still leave a wide one: up to 45 % for
  a result that never appeared (a one-sided limit). They take the albums as
  independent, which those of one artist are not, so they are optimistic.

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
| `filtered-…` | **Innocent:** a steep low-pass at that frequency |
| `filtered-…-at-48000` | The same, and also raised from 44.1 to 48 kHz with a steep filter |

The `raised-…` and `filtered-…` versions are made in 24-bit whole numbers, so
loud peaks can clip. Clipping leaves sound above the old highest frequency,
which can weaken the evidence of upsampling and can add holes.

## Results on the held-out set

| Required (spec §6.3) | Target | Result |
|---|---|---|
| Genuine tracks reported almost certain | 0 | 0 of 61 |
| Genuine tracks reported suspicious of a lossy origin | at most 2 % | 0 of 61 |
| MP3 up to 192 kbps reported suspicious or higher | at least 95 % | 100 % |
| 16 bits padded to 24 | 100 % | 61 of 61 |

#### Lossy origin, held-out set

The `raised-…` and `padded-24` versions are left out: none showed a lossy origin.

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

- **MP3, AAC up to 192 kbps and Vorbis** are recognised. MP3 at 192
  and 320 kbps still is after a cut, or a change of volume with dither; the
  others were not tried disguised, except AAC at 256 kbps.
- **AAC at 256 kbps** almost always stays suspicious: its framing shows, but there
  is seldom evidence of another kind, and rule V2 asks for both.
- **Opus** is only suspicious, for its cutoff. Its framing is not detected, so
  it is listed as not covered.
- **A steep low-pass at 20 kHz** makes a genuine recording suspicious in every
  track, so a genuine disc mastered that way will be too. It never becomes
  almost certain.
- **Holes** also appear in some of these innocent versions: with a low-pass at
  20 kHz, in 12 of the 61 held-out tracks; at 20.5 kHz, in 19, and in 2 of those
  nothing else makes them suspicious. Clipping may be the cause; it was not
  proved.
- **Upsampling** to 96 or 192 kHz is noticed when the filter was steep, and never
  when it was the short one. **From 44.1 to 48 kHz it was missed** in every file:
  in `mp3-320-at-48000` and `filtered-20500-at-48000`, "no indications" is a
  miss, because the low-pass had already removed the sound that the check looks
  for. A plain raise to 48 kHz was not tried. Without genuine high-resolution recordings to test it on,
  rule V9 keeps it at suspicious at most.

## Thresholds

The one changed in calibration is the lowest score that counts as codec framing
in a part, from 3.5 to 5.0. In the 69 tuning originals no alignment was shared
by three parts even at 3.5, and at 5.0 no more than one part of a track passes.
Every MP3, AAC and Vorbis version still shows its framing at 6.0. The other
thresholds stay as they were: no original was flagged.

**One genuine album comes close.** In the tuning set, 11 of the 12 tracks of
one album have an abrupt cutoff in most of their parts, at 20.65 to 20.75 kHz.
A cutoff counts below 20.5 kHz. A genuine disc with a filter slightly lower
would be suspicious in every track. The limit was not lowered, because it would
lose coded versions whose cutoff is almost as high.

 All of them are in `crates/fi-analysis/src/thresholds.rs`.

The synthetic signals of the tests keep watch over the margin in CI
(`calibrated_detectors_keep_their_margins`).

## Results on the tuning set

In the first tuning run 179 analyses in a row failed because ffmpeg aborted;
the cause was not found. They succeeded when their lines were removed and
the run was repeated, and the two later
runs had no error.

#### Lossy origin, tuning set

The `raised-…` and `padded-24` versions are left out: none showed a lossy origin.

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

## Damage in the sound (D6 to D9)

Every original as it is, and again with damage put in at 8 known places of
each. The limit is one original in 100 with a finding of D6 to D8.

| | Tuning | Held out |
|---|---|---|
| Originals with a dropout, or stuck samples | 0 of 69 | 0 of 61 |
| Originals with a click | 0 of 69 | 1 of 61 |
| Originals cut at the end, with the next track in view | 0 of 69 | 0 of 61 |
| Dropouts found, of 2, 20 and 200 ms | 100 % | 99 % |
| Runs of 40 and 200 stuck samples found | 99 % | 98 % |
| Clicks of 5, 10 and 30 % of full scale found | 10, 20 and 50 % | 10, 19 and 49 % |

The one finding makes 1 in 130 over both sets, and 1 in 61 in the held-out
one alone, so the limit is met only with both together. By its samples it is a
real click of the recording: one sample at half the level of all those around. **Most clicks are
missed:** in loud music they hide in the sound itself. The first version of D8
flagged 3 of the 69 tuning originals, at a step and at drum strokes; asking for
the exact trace of one sample out of place removed them. With a clearance of 6
instead of 10 it found 66 % of the largest clicks, and flagged 6 originals.

What is found is counted by how many more places there are than before, not by
their position.

Real damage has other forms: a player that repeats a block, or fills it in. It
was not tested, and is not found.

## Repeating it

It needs `ffmpeg` with the encoders above and soxr. Write a list of your own
recordings, one per line, with tabs between the fields: album number, class
(`verified`, `free`, `synthetic` or `unknown`) and path. Even album numbers are
for tuning, odd ones are held out.

```sh
cargo run --release -p fi-calibration -- run list.tsv results.tsv --set tuning
cargo run --release -p fi-calibration -- summary results.tsv
cargo run --release -p fi-calibration -- damage list.tsv tuning
```

An interrupted run goes on where it stopped. An analysis that failed counts as
done: remove its line to repeat it. Results hold numbers, never names;
keep them and the list in `test-data/`, which git ignores.
