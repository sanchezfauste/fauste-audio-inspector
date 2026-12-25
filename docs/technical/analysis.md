# Analysis

`fi-analysis` streams a file once through the detectors of spec §5 and returns
a `Report`. The detectors measure; the rules in `fi-model` decide what it
means.

> The thresholds are version 1. [Calibration](calibration.md) says how they
> were chosen, and how often each result appeared on recordings of known
> origin. Upsampling is never "almost certain" yet (rule V9): it was not tested
> on genuine high-resolution recordings.

## Parts

A track is looked at in parts of 32 768 frames, one every 10 s, or closer
together in short tracks to have about 8. Every detector answers for each
part: found, not found, or *too little sound to tell*. The last is never
counted as "not found". A track under 5 s, or with fewer than 4 parts that
could be assessed, is `NotAssessed` (V8), with the reason; what was found
stays in the report as evidence. `Report::coverage` says how many parts each
detector could assess. Effective bits are counted over
every sample instead.

## Detectors

### D1 Cutoff (`spectrum.rs`)

The mean spectrum of a part, in dB over the noise of rounding to 16 bits. A
wall is the steepest fall between 10 kHz and the top, over 300 Hz, if nothing
rises again after it. Levels are averaged in dB, so that one tone does not
pass for a band with sound. It counts when it is steep, below 20.5 kHz, and
at the same frequency in most parts.

### D2 Codec framing (`framing.rs`)

A lossy encoder transforms the audio in blocks and rounds each line, most of
the weak ones to zero. The same transform on the decoded audio, with its
blocks in the same place, gives those zeros back. One sample to the side they
are gone.

- For each of the 576 (MP3) or 1024 (AAC, Vorbis) alignments, the statistic is
  the mean of ln(1 + |line| / rounding noise) between 6 and 15.5 kHz over
  eight blocks. Zeros count for almost nothing, however loud the rest is.
- The score is how far the lowest alignment lies below the median of all, in
  robust standard deviations.
- It is measured on each channel and, for stereo, on the sum and the
  difference: joint-stereo encoders round those.
- AAC is tried with its two windows. Vorbis moves its blocks by multiples of
  128 samples, so its alignments are compared modulo 128.
- Evidence needs one alignment shared by several parts.

Three things that are not a codec can look like one, and are left out: a dip
shared by the neighbouring alignments; a sound that repeats itself exactly
within a part, such as a steady click; and the very same audio in several
parts, as in a loop, which counts once.

### D3 Band holes (`holes.rs`)

A 1 kHz band above 10 kHz that falls from clear sound to rounding noise within
1024 samples, while one of the two bands below keeps its level to within 6 dB.
In a sound that dies away, such as a cymbal, they all fall.

### D4 Upsampling (`spectrum.rs`)

For files above 44.1 kHz: a wall between 94 % and 101 % of the highest
frequency of a lower rate, and whether anything lies above it. 32 kHz is not
among the lower rates: its wall at 16 kHz is also what an MP3 at 128 kbps
leaves. The wall is looked for in a wider band and must lie inside that
range: a low-pass just below it is not upsampling.

A gentle filter lets a mirror image of the highest sounds through and leaves
no wall, so audio raised with one is missed.

The noise of DSD rises above some 25 kHz, so in audio converted from it a wall
(D1 and D4) need only be quiet for 3 kHz above. Of 36 local DSD tracks, one
showed the wall of 44.1 kHz, and its spectrum confirms it: 44 dB less at 22.2
than at 20 kHz.

### D5 Effective bits (`bits.rs`)

The lowest bit that any sample of any channel uses.

### D6 to D9 Damage in the sound (`damage.rs`)

Looked for along the whole track, not in parts, with about two seconds in
memory. None of them changes the result of the track.

- **D6 dropout:** 1 to 500 ms of zeros in every channel, with sound right before
  and after.
- **D7 stuck samples:** 32 equal samples or more (at 44.1 kHz) other than zero,
  in a wave that moves before and after, and well below the peak of the channel:
  nearer it is clipping.
- **D8 click:** one sample away from the cubic through its neighbours, with the
  trace that leaves in the two on each side and nothing like it around.
- **D9 cut end:** sound in the last 10 ms that does not fade. It is said only of a
  whole folder, when the next track does not start with sound.

More than 8 dropouts, 8 stuck places or 12 clicks are taken as part of the
recording. So is a wave that is flat around the stuck place as well: a square, one held
on purpose, or audio of few bits.

## Mastering (`mastering.rs`)

`MasteringMeter` takes every block, of lossy files too, and holds a tenth of a second.
What to say of its figures is decided in `fi-model::mastering` (rules M1 to M8 of the
[phase 3 design](../superpowers/specs/2026-12-24-phase3-mastering-design.md)).

- **Loudness, its range and the true peak** come from the `ebur128` crate. The tests make
  signals 1 to 5, 9, 10 and 15 to 19 of EBU Tech 3341 and 1 to 4 of Tech 3342, and
  ask for the tolerances of those documents. The ones that need audio of the EBU are
  not covered.
- **Dynamic range:** blocks of 3 s; per channel, its second highest peak over the
  quadratic mean of the loudest fifth of the blocks; the mean of the channels that have
  sound. Against 40 published values of three albums, 37 are the same and three differ by one.
  Those albums are DSD, so the comparison goes through a conversion to PCM that was not the same.
- **Clipping:** 3 equal samples or more at the highest or lowest level of the channel, if
  that is above −1 dBFS, counted in places of 10 ms. Of the 130 reference recordings,
  one has enough to be told.
- **Average spectrum:** frames of 8192 samples with a Hann window, added by thirds of an
  octave, where a sine of full scale is 0 dB.

It adds about 7 % to the time of an analysis.

## What the results cannot rule out

`Report::limits` lists it for each file: high-bitrate lossy sources, lossy
sources whose sample rate was changed, codecs without a detector, codec
framing above 48 kHz, and padding hidden by gain or dither.

## Speed

About 0.3 s of work per part. A CD of 9 tracks took 19 s with three
processes on a desktop computer.
