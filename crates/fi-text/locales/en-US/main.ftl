# Fauste Audio Inspector, English (the source language).
# Never say that a file is false: say what was found (spec §4.3, §4.4).

decimal-separator = .

## The one result of a track

headline-damaged = Damaged
headline-lossy = Lossy almost certain
headline-upsampled = Upsampling almost certain
headline-suspicious = Suspicious
headline-not-assessed = Not assessed
headline-no-indications = No indications

integrity-intact = Intact
integrity-damaged = Damaged
integrity-cannot-be-verified = Cannot be verified

## What was found, in a sentence

summary-damaged = The file is damaged: part of its audio is missing or is not what was encoded.
summary-lossy-almost-certain = This audio was very probably made from a lossy file ({ $codec }).
summary-lossy-suspicious = Something in this audio is typical of lossy files, but it also has innocent explanations.
summary-lossy-clean = The check for a lossy origin found nothing unusual.
summary-lossy-format = This file is in a lossy format, so there is no lossy origin to look for.
summary-upsampled-almost-certain = This audio was very probably made at { $source } kHz and raised to { $rate } kHz later.
summary-upsampled-suspicious = This audio may have been made at { $source } kHz and raised to { $rate } kHz later.
summary-padded = Only { $used } of its { $stated } bits carry information.
summary-no-indications = The checks found nothing unusual. That does not prove where the audio comes from.
summary-not-assessed-lossy = It could not be checked for a lossy origin: { $reason }
summary-not-assessed-upsampled = It could not be checked for upsampling: { $reason }

reason-unknown-format = this format is not known to be lossless.
reason-too-short = the track is too short.
reason-too-quiet = the track is silent or nearly so.
reason-no-high-sound = it has too little sound in the high frequencies that are examined.
reason-repeating = its sound repeats so exactly that chance would look like evidence.
reason-too-damaged = there is too little undamaged audio in a row.
reason-rate-not-covered = the check does not cover this sample rate.
reason-rate-too-low = nothing lower is commonly raised to this sample rate.

## Evidence

evidence-cutoff = The sound stops abruptly at { $khz } kHz.
evidence-framing = There are traces like those of { $codec } encoding, all at the same alignment.
evidence-framing-certain = There are traces of { $codec } encoding, all at the same alignment.
evidence-holes = High frequencies, from { $khz } kHz up, switch off and on in blocks.
evidence-wall-empty = The sound stops where that of a { $source } kHz recording ends, and there is nothing above.
evidence-wall = The sound stops where that of a { $source } kHz recording ends, though something remains above.
evidence-padded = { $unused ->
    [one] The lowest bit of every sample is zero.
   *[other] The lowest { $unused } bits of every sample are zero.
}
evidence-gap = Audio is missing between { $from } and { $to }.
evidence-gap-short = { $ms } ms of audio are missing at { $at }.
evidence-corrupt = There is damaged data at { $at }.
evidence-truncated = The file ends early: { $decoded } of { $expected } are there.
evidence-truncated-short = The file ends early: the last { $ms } ms are missing.
evidence-incomplete = The file should last { $expected }, but only { $decoded } could be read.
evidence-incomplete-short = The last { $ms } ms of the file could not be read.
evidence-non-finite = { $count ->
    [one] One sample is not a valid number, at { $at }.
   *[other] { $count } samples are not valid numbers, the first at { $at }.
}
evidence-checksum = The audio is not what was encoded: its checksum does not match.
evidence-more-faults = { $count ->
    [one] There is one more fault.
   *[other] There are { $count } more faults.
}

share-throughout = Found in { $parts } of the { $of } parts analysed ({ $percent } %), throughout the track.
share-between = Found in { $parts } of the { $of } parts analysed ({ $percent } %), between { $from } and { $to }.

## What else could explain it

alternative-cutoff = The recording was filtered when it was mastered, or comes from an old or broadcast source.
alternative-framing = The record label itself released it from a lossy master, or used a lossy sample in the mix.
alternative-holes = A noise gate or strong noise reduction was used, or the music is synthetic and very sparse.
alternative-wall = It was recorded or mastered at the lower rate, or has no sound at such high frequencies.
alternative-padded-16 = A 16-bit master was delivered in a larger file. The sound is the same.
alternative-padded = It was recorded or processed with { $used } bits, and stored in { $stated }. The sound is the same.
alternative-damaged = The download or the copy was interrupted, or the disk has errors.

## What you can do

advice-compare = Compare it with another edition, or with a rip of the disc.
advice-ask = If you bought it, ask the shop where its master comes from.
advice-original-rate = If so, it needs no replacement: it holds what a file at the lower rate would hold, in more space.
advice-again = Download or copy the file again, and keep this one until the new one is checked.
advice-nothing = Nothing needs to be done.
advice-other-check = Its origin can still be checked in other ways, such as by comparing it with another edition.

## What the result cannot rule out

limit-high-bitrate-lossy = Lossy files of high quality can leave too few traces to be noticed.
limit-resampled-lossy = A change of sample rate erases most traces of a lossy file.
limit-not-covered-codecs = There is no specific check for some codecs, such as Opus.
limit-framing-not-covered = Above 48 kHz, traces of codecs are not looked for, only a cutoff.
limit-hidden-padding = A change of volume or added noise can hide that a file had fewer bits.
limit-gentle-upsampling = Upsampling with a gentle filter, or of a source without high frequencies, is not noticed.
limit-coverage = { $parts } of the { $of } parts of the track could be examined.
limit-intact = Intact only means that the file holds what was encoded into it, wherever that came from.
limit-cannot-be-verified = The file carries no checksum of its audio, so a small change in it cannot be ruled out. Most formats have none.

## How reliable the result is

calibration-lossy = { $count ->
    [0] In tests with { $tracks } genuine tracks from { $albums } albums, none gave this result.
   *[other] In tests with { $tracks } genuine tracks from { $albums } albums, { $count } gave this result.
}
calibration-one-artist = All of them were by one artist. Other music has not been tested, and could behave differently.
calibration-filtered = But when a steep filter at 20 kHz was applied to those same tracks, all of them gave it.
calibration-other-format = Genuine recordings like this one were not tested: all were at 44.1 kHz and 16 bits.
calibration-upsampled = The upsampling check has not been tested with genuine high-resolution recordings.

## Files that could not be analysed

error-io = The file could not be read: { $error }
error-unsupported = The format is not supported.
error-stereo-flac-32 = Stereo FLAC of 32 bits is not supported yet.
error-no-audio = The file has no audio.
error-malformed = The file is malformed: { $error }
error-crashed = The file could not be analysed because of an error in the application.

## Headings of the explanation

heading-why = Why?
heading-alternatives = What else could explain it?
heading-advice = What can I do?
heading-limits = What this cannot rule out
heading-calibration = How reliable is this?

## Command line

cli-about = Examines audio files and explains what their sound shows. Files are only read, and nothing leaves this computer.
cli-paths = Files, or folders with everything inside them
cli-why = Explain each result in full
cli-lang = Language of the results: { $languages }
cli-jobs = Files analysed at the same time
cli-help = Show this help
cli-version = Show the version
cli-exit-codes = Exit code: 0 if nothing was found or a file could not be assessed, 1 if a file is suspicious or damaged, 2 if one could not be analysed.
cli-no-audio = There are no audio files here.
cli-not-analysed = Not analysed
