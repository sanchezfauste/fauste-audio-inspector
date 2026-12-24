# Phase 3: Mastering — Design

Extends the [design spec](2026-12-24-fauste-audio-inspector-design.md), §12. Rules, language and anti-goals of that document apply.

## 1. Intent

Answer the third question, *how was it mastered?*, for someone who is not an engineer: say what was measured, in plain words, with its time, and what it usually sounds like. An expert finds the same standard figures they already use.

**Non-goals.** No score and no "well mastered". No advice to change the audio. No opinion on whether loud is worse: the figures and what they imply for listening are enough.

## 2. Approaches

| Approach | For | Against |
|---|---|---|
| **`ebur128` for loudness, our own code for the rest (chosen)** | A port of the reference library, checked against the EBU signals; small | One dependency more |
| Everything our own | No dependency | A second implementation of a standard to keep right |
| Take the code of Fauste Player | Shared behaviour | That repository is not changed, and its needs are those of playback |

## 3. What is measured

In the same pass, over the whole track, for lossless and lossy files alike: here a lossy file is as good a subject as any.

| Figure | Definition | Checked against |
|---|---|---|
| Integrated loudness, and the loudest 3 seconds with their time | ITU-R BS.1770, EBU R 128 | EBU Tech 3341 signals 1 to 5, 9 and 10, made by the tests: ±0.1 LU |
| Loudness range (LRA) | EBU Tech 3342 | Its signals 1 to 4: ±1 LU |
| True peak and sample peak | BS.1770 annex 2 | Tech 3341 signals 15 to 19: +0.2/−0.4 dB |
| Peak to loudness (PLR) | True peak less integrated loudness | |
| Dynamic range (DR) | The published DR14 method: 3 s blocks; for each channel, its second highest block peak over the quadratic mean of the loudest fifth of the blocks' RMS (times √2); the mean of the channels that have two such peaks, rounded. Not given if it is below 0: too little of the track is loud for it to mean something | Reports made by others for local recordings: the same whole number |
| Clipping | Runs of 3 samples or more at the same value, which is the highest or lowest of the channel, and above −1 dBFS at the least. Counted in places of 10 ms, so that both channels, or one wave after another, are not many | Signals clipped by the tests |
| Channels | Correlation of left and right over the track; difference of level; whether they are identical, or one is silent | Synthetic signals |
| DC offset | Mean of each channel | Synthetic signals |
| Noise floor | The quietest 400 ms that is not digital silence, unweighted | Synthetic signals |
| Average spectrum | Mean power by third of an octave, 20 Hz to 20 kHz or more. Its frames last the same at every rate | Tones and white noise |

Loudness and true peak are given from 8 to 768 kHz and up to 8 channels, in the order of WAV and FLAC. In 6.1 and 7.1 the channels at the sides weigh 1.41 and those behind weigh 1, as in table 3 of BS.1770-4. The curve keeps the first hundred hours.

A lossy file decodes above full scale when its peaks do: such samples count for the peaks as they are.

## 4. What is said (`fi-model::mastering`, pure rules)

| Rule | Condition | Statement |
|---|---|---|
| M1 | 10 clipped places or more, or one of 10 samples | "Peaks are cut flat in *n* places", with their times. It can be heard as harshness, and it can be a choice |
| M2 | True peak above +0.3 dBTP | "Between samples the wave goes over the limit by *x* dB": some equipment distorts there. Where the samples themselves go over, it does not say "between samples" |
| M3 | DR is known | One sentence that places DR: up to 7, "little difference between loud and quiet moments"; 8 to 13, "moderate"; 14 or more, "wide". Never better or worse. Only a track of −14 LUFS or louder is said to be like music pushed to sound loud |
| M4 | Left and right identical | "It is mono, in two channels" |
| M5 | One channel silent, or 6 dB quieter or more all along | Said, with which one |
| M6 | Correlation below −0.5 over the track | "The channels cancel each other in part": hollow in stereo, and much is lost in mono |
| M7 | DC offset above 0.5 % of full scale | Said, with how much |
| M8 | Shorter than 3 s, silent, or with too little sound | DR and loudness are not given, and the reason is said |

- None of them changes the headline or the exit code: mastering is not authenticity.
- The limits of M3 are ours, described as such in the user guide, and change no figure.
- An album adds: its DR (the mean of the rounded values of its tracks, rounded, as others publish it) and how loud its quietest and loudest track are. The loudness of the whole is left out: the standard asks for all the audio again.

## 5. How it is shown

- **Window:** a part "How is it mastered?" in each track, with the statements and `[Show]` where there is a time. Over the picture, a choice: **Spectrogram**, **Loudness** along the track (short-term, with the integrated value as a line) and **Average spectrum**. Drawing them needs no second decoding.
- **Command line:** with `--why`, the statements and a line `DR 9 · −10.2 LUFS · LRA 6.1 LU · −0.1 dBTP`. Without it, nothing changes.
- **All the figures** lists every value of §3.

## 6. Memory and speed

One value of short-term loudness for every second, two for every 3 s of each channel, the places that are clipped, and the sums: some kilobytes for an hour. The histogram mode of `ebur128` keeps no history. Target: at most 25 % more time than Phase 2 on CD audio.

## 7. Risks

- DR is defined by the programs that compute it. Ours is compared with their reports; a difference of one unit at a rounding edge is possible and is documented.
- The momentary loudness is left out: with the precision of the standard it costs more than all the rest, and it adds nothing for a listener.
- True peak is an estimate: BS.1770 allows an error of some tenths, so M2 needs more than 0.3 dB over the limit.

## 8. Plan

One: measurement and rules, texts and command line, window.
