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
summary-dsd-from-pcm = This audio may have been made at { $source } kHz and converted to DSD later.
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
evidence-dsd-wall = The sound stops where that of a { $source } kHz recording ends. Above it there is, at most, the noise of DSD itself.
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
alternative-dsd-wall = Many SACDs were made like that by the record label itself, from its digital master. It is not a fault: the disc holds what the master had.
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
limit-dsd-noise = Every DSD has noise above what can be heard: from some 25 kHz in DSD64, and higher in the others. It is not a fault, but it can hide what else is there.
limit-dsd-source = DSD made from a digital recording of a high sample rate, or with a gentle filter, is not noticed.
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
error-hybrid-wavpack = WavPack with loss, or with a correction file, is not supported.
error-multichannel-wavpack = WavPack with more than two channels is not supported.
error-dsd-wavpack = DSD inside WavPack is not supported.
error-float-monkeys-audio = Monkey's Audio with floating-point samples is not supported.
error-compressed-dsd = DSD compressed with DST is not supported.
error-multichannel-opus = Opus with more than two channels is not supported.
error-no-audio = The file has no audio.
error-malformed = The file is malformed: { $error }
error-crashed = The file could not be analysed because of an error in the application.
error-changed = The file has changed since it was analysed. Analyse it again.
error-no-window =
    The window could not open: { $error }
    It needs a graphics driver with OpenGL 2 or newer, which some virtual machines and remote desktops do not have. The command fauste-inspect works without it.

## Headings of the explanation

heading-why = Why?
heading-alternatives = What else could explain it?
heading-advice = What can I do?
heading-limits = What this cannot rule out
heading-calibration = How reliable is this?

## Worth a listen: what may be damage in the sound itself

heading-listen = Worth a listen
heading-album = Its album
summary-worth-a-listen = Nothing unusual was found about where the audio comes from, but there is something worth a listen.
listen-dropouts = { $count ->
    [one] The sound falls to complete silence for an instant at { $times }. It may be a skip of a bad copy, or part of the music.
   *[other] The sound falls to complete silence for an instant { $count } times: { $times }. They may be skips of a bad copy, or part of the music.
}
listen-dropouts-habit = The sound falls to complete silence for an instant { $count } times. So many are usually part of the music.
listen-stuck = { $count ->
    [one] The wave stays still for an instant at { $times }. It may be an error of a copy, or part of the music.
   *[other] The wave stays still for an instant { $count } times: { $times }. They may be errors of a copy, or part of the music.
}
listen-stuck-habit = The wave stays still for an instant { $count } times. That many are usually part of the music.
listen-clicks = { $count ->
    [one] There may be a click at { $times }: a single sample is out of place.
   *[other] There may be { $count } clicks: { $times }. In each, a single sample is out of place.
}
listen-clicks-habit = There are { $count } single samples out of place. So many are usually part of the music, or come from a vinyl record.

## How a track was mastered

heading-mastering = How is it mastered?
mastering-silent = The track is silent, so there is nothing to measure.
mastering-too-short = The track is too short, or has too little sound, to measure its dynamic range.
mastering-pushed = Its peaks stand out little from the rest of the sound: it is loud, with a low dynamic range. That is usual in music pushed to sound loud.
mastering-narrow = Its peaks stand out little from the rest of the sound: it has a low dynamic range. That is also how steady sounds are, such as an organ.
mastering-moderate = Its peaks stand out somewhat from the rest of the sound: it has a medium dynamic range.
mastering-wide = Its peaks stand out a lot from the rest of the sound: it has a high dynamic range. That is usual where the volume was not pushed.
mastering-clipped = { $count ->
    [one] The top of the wave is cut flat in one place, at { $at }. It can be heard as harshness, or be on purpose.
   *[other] The tops of the wave are cut flat in { $count } places, the first at { $at }. It can be heard as harshness, or be on purpose.
}
mastering-over-limit = Between its samples the wave goes over the limit by { $db } dB, at { $at }. Some equipment distorts there.
mastering-samples-over-limit = The wave goes over the limit by { $db } dB, at { $at }. Some equipment distorts there.
mastering-mono = Both channels are identical: it is mono, stored as stereo.
mastering-silent-left = The left channel is silent all along.
mastering-silent-right = The right channel is silent all along.
mastering-quieter-left = The left channel is { $db } dB quieter than the right one on average.
mastering-quieter-right = The right channel is { $db } dB quieter than the left one on average.
mastering-opposite = The channels cancel each other in part: it can sound hollow in stereo, and lose much in mono.
mastering-offset = The wave is off centre by { $percent } % of the scale. It is not heard, but it leaves less room for the peaks.
album-mastering = The dynamic range of the whole is DR { $dr }. Its tracks go from { $low } to { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Matches what was recorded
album-matches-note = The audio has not changed since that rip. This does not say how good the rip was, nor how the disc was made.
album-matches-line = { $count ->
    [one] { $paper }: the audio of its only track is exactly what it records.
   *[other] { $paper }: the audio of its { $count } tracks is exactly what it records.
}
album-matches-in-part = Matches in part
album-matches-part-line = { $paper }: the audio of { $count } of its { $total } tracks is exactly what it records.
album-others = It also records that { $count } other rips were the same.
album-files-match-line = { $count ->
    [one] { $paper }: the one file it names is exactly the one it records.
   *[other] { $paper }: the { $count } files it names are exactly those it records.
}
album-differs = Differs from what was recorded
album-differs-note = Other explanations are a damaged file, a change of volume, a trimmed silence, another pressing of the disc, or a log put there from another copy.
album-differs-line = { $paper }: the audio is not what it records in: { $tracks }.
album-differs-rest = { $count ->
    [one] In one other track it is.
   *[other] In { $count } others it is.
}
album-other-audio-line = { $paper } speaks of other audio: no track here is what it records.
album-not-found-line = { $paper }: none of the tracks that could be compared is one that it records. There are not as many as it speaks of, or some could not be read, so it proves nothing.
album-disc-differs-line = { $paper }: it has only one sum for the whole disc, and it is not that of these files together. Pauses saved in another way are enough for that, so it proves nothing.
album-files-differ = Files changed since
album-files-differ-note = Editing the tags of a file is enough to change it. That does not mean that its sound changed.
album-files-differ-line = { $paper }: these files are not exactly those it records: { $tracks }.
album-nothing = Nothing to compare
album-nothing-line = { $paper }: nothing here can be compared with it. Rip logs speak only of audio at CD quality.
album-nothing-files-line = { $paper }: none of the files here could be compared with it.
album-paper-too-large = { $paper } was not read: it is too large.
album-paper-unreadable = { $paper } could not be read.
album-missing = { $count ->
    [one] { $paper } also speaks of a track that is not here: { $tracks }.
   *[other] { $paper } also speaks of { $count } tracks that are not here: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } also names a file that is not here.
   *[other] { $paper } also names { $count } files that are not here.
}
album-ends-unknown = AccurateRip leaves out the first and last moments of a disc (a fifteenth of a second), and { $paper } does not confirm them in: { $tracks }.
album-extra = { $paper } says nothing about: { $tracks }.
album-not-compared = These could not be compared with { $paper }: { $tracks }.
album-cut = Worth a listen
album-cut-at-end = The sound stops suddenly at the end of: { $tracks }. They may be incomplete, or made to end like that.
album-not-alike = Not all alike
album-odd-format = Not in the format of the rest: { $tracks }.
album-odd-rate = Not at the sample rate of the rest: { $tracks }.
album-odd-bits = Not with the bits of the rest: { $tracks }.
album-odd-lossy = The check for a lossy origin did not give the result of the rest in: { $tracks }.

## Command line

cli-about = Examines audio files and explains what their sound shows. Files are only read, and nothing leaves this computer.
cli-paths = Files, or folders with everything inside them
cli-why = Explain each result in full
cli-lang = Language of the results: { $languages }
cli-jobs = Files analysed at the same time
cli-help = Show this help
cli-version = Show the version
cli-exit-codes = Exit code: 0 if nothing was found or a file could not be assessed, 1 if a file is suspicious or damaged, or its audio is not what a rip log records, 2 if one could not be analysed.
cli-no-audio = There are no audio files here.
cli-unknown-language = There is no language { $tag }. These are: { $languages }
cli-folder = Folder { $name }
cli-not-analysed = Not analysed

## The window

app-add-files = Add files
app-add-folder = Add folder
app-cancel = Cancel
app-clear = Clear list
app-again = Analyse again
app-remove = Remove from the list
app-remove-help = The file itself is not touched.
app-progress = { $done } of { $all }
app-listing = Reading folders…
app-empty-title = Drop an album or some files here
app-empty-text = They are examined on this computer, and never changed.
app-drop = Drop to add
app-choose = Choose a track to see its result.
app-show = Show
app-show-help = Show it on the spectrogram
app-waiting = Waiting
app-waiting-text = This file is waiting to be analysed, or is being analysed now.
app-cancelled = Cancelled
app-cancelled-text = Its analysis was cancelled. Add it again to analyse it.
app-audio-files = Audio files
app-integrity = Integrity: { $result }
app-integrity-kept = Integrity: { $result }, the last time it was read

app-channels = Channels
app-channel-mean = All channels
app-channel = Channel { $n }
app-zoom-in = Zoom in on time
app-zoom-out = Zoom out of time
app-zoom-in-hz = Zoom in on frequency
app-zoom-out-hz = Zoom out of frequency
app-zoom-reset = Show everything
app-spectrogram = Spectrogram
app-spectrogram-help = Time from left to right, frequency from bottom to top; the lighter, the louder. The wheel zooms time, Ctrl and the wheel zoom frequency, and dragging moves. With the keyboard: + and − for time, Page Up and Page Down for frequency, the arrows to move and 0 to see everything.
app-spectrogram-working = Computing the spectrogram…
app-spectrogram-closer-failed = The spectrogram cannot be shown closer: { $error }
app-spectrogram-crashed = there was an error in the application.
app-spectrogram-failed = The spectrogram cannot be shown: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Loudness
app-loudness-picture = Loudness along the track, between { $low } and { $high } LUFS
app-spectrum = Average spectrum
app-spectrum-picture = Average spectrum, with the most sound around { $hz }
app-picture-nothing = There is nothing to draw: the track is silent or too short, or its format is not one that can be measured.
app-whole-track = The whole track

app-close = Close
app-settings = Settings
app-language = Language
app-language-system = That of the system
app-threads = Files analysed at the same time
app-threads-automatic = Automatic
app-threads-help = Fewer files at the same time leave the computer freer for other things. A change counts for the files you add afterwards.
app-range-low = Spectrogram, darkest level
app-range-high = Spectrogram, lightest level
app-find = Find by name
app-show-what = What to show
app-show-all = Everything ({ $n })
app-show-attention = Needs attention ({ $n })
app-show-listen = Worth a listen ({ $n })
app-show-not-assessed = Not assessed ({ $n })
app-nothing-found = No track matches.
app-keep-list = Keep the list for the next time
app-keep-list-help = The list is kept on this computer, with the paths of what you added. Its folders are read again each time.
app-stored = Stored results
app-stored-help = The results are kept on this computer, so that a file that has not changed is not analysed again. They hold no names.
app-stored-none = There are none
app-stored-forget = Forget them ({ $mb } MB)
app-settings-unsaved = The settings cannot be saved, and will last until you close the application: { $error }
app-settings-unreadable = The saved settings could not be read, so the usual ones are in use.
app-about = About
app-version = Version { $version }
app-licence = Licence:
app-disclaimer-evidence = A result is evidence, not proof. The application describes what a signal looks like; it cannot know who made a file, or why. Do not rely on a result alone to accuse a person or a seller, to ask for a refund or to throw a file away.
app-disclaimer = Developed with substantial help from AI tools. It may contain errors and comes without any warranty: you use it at your own risk.
app-notices = It includes these components and open-source Rust libraries, each under its own licence:
app-notices-open = Licences of the libraries

heading-figures = All figures

figure-length = Length
figure-checksum = Checksum
figure-cutoff = Cutoff frequency
figure-framing = Codec framing
figure-holes = High-frequency holes
figure-wall = Upsampling
figure-bits = Effective bits
figure-framing-parts = Parts examined for codec framing
figure-cutoff-parts = Parts examined for a cutoff
figure-dr = Dynamic range (DR)
figure-loudness = Loudness
figure-loudest = Loudest 3 seconds
figure-loudness-range = Loudness range (LRA)
figure-true-peak = True peak
figure-sample-peak = Peak of the samples
figure-plr = From loudness to peak (PLR)
figure-clipping = Cut peaks
figure-correlation = Likeness of the channels (from −1 to 1)
figure-balance = Left channel over the right one
figure-offset = Wave off centre
figure-quietest = Quietest moment
figure-thresholds = Version of the calibration
figure-none = not found
figure-not-examined = not examined

value-checksum-match = matches
value-checksum-mismatch = does not match
value-checksum-missing = could not be compared
value-cutoff = { $khz } kHz, falls { $db } dB
value-framing = { $codec }, score { $score }
value-from = from { $khz } kHz
value-at = { $value }, at { $at }
value-clipping = { $count ->
    [one] 1 place, of { $longest } samples
   *[other] { $count } places, up to { $longest } samples
}
value-of = { $parts } of { $of }

format-bits = { $count } bits
format-pcm = PCM
format-float = float

## Terms explained. The words are separated by bars.

term-lossy = lossy
term-lossy-help = Lossy formats, such as MP3 and AAC, throw away part of the sound to take less space. It does not come back when the file is converted to a lossless one.
term-dsd = DSD
term-dsd-help = The way SACD discs store sound: samples of a single bit, millions of times a second. It is examined after converting it to ordinary samples.
term-upsampling = upsampling|raised to
term-upsampling-help = Changing audio to a higher sample rate than it was made at. The file grows, and no detail is gained.
term-traces = traces
term-traces-help = Codecs round the sound in a way of their own. That rounding can still be measured after the file is converted to another format.
term-alignment = same alignment
term-alignment-help = Codecs cut the sound into blocks of equal length. Their traces only show when the file is read from where those blocks begin, so finding them always at the same place is hardly chance.
term-cutoff = stops abruptly|cutoff
term-cutoff-help = The frequency above which there is no sound. Lossy formats often cut the highest sounds, which are the hardest to hear. Some recordings are filtered that way too.
term-khz = kHz
term-khz-help = Thousands of vibrations per second. The more, the higher the sound. Young people hear up to about 20 kHz, and adults less.
term-checksum = checksum
term-checksum-help = A number worked out from the audio when the file was made. If the audio changes, it no longer matches.
term-bits = bits
term-bits-help = How finely each sample is stored. A CD uses 16. More of them only lower a noise that is already very faint.
term-master = master|mastered
term-master-help = The final version of a recording, from which the copies are made.
term-dynamics = dynamic range
term-dynamics-help = How far the peaks are above the loudest passages. A low one sounds dense and even; a high one leaves drums and attacks more room. Neither is better by itself.
term-dr = DR
term-dr-help = Dynamic range in decibels, as published for many albums. It can be compared between editions of the same album. A vinyl or a filtered copy can give a higher figure from the same master.
term-lufs = LUFS
term-lufs-help = The unit of loudness as it is perceived. Closer to zero is louder. Streaming services usually play music at around −14.
term-lra = LRA
term-lra-help = Loudness range: how much the loudness changes along the track, between its quiet and loud passages.
term-dbtp = dBTP
term-dbtp-help = The highest point of the wave once it is turned into sound, also between samples. Above 0, some equipment distorts.
term-mono = mono
term-mono-help = The same sound in both loudspeakers. Many old recordings are like that.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Evidence, not proof

# Saving a result.
app-save = Save
app-save-track = Report of this track
app-save-album = Report of its album
app-save-picture = Picture
app-saving = Saving…
app-saved = Saved in { $place }
app-not-saved = It could not be saved: { $error }

## Comparing by ear

app-listen = Compare by ear
app-listen-help = Hear a passage of this track next to another version of it. Nothing but their sound differs between the two.
app-listen-start = Passage from
app-listen-with = Compare with
app-listen-mp3 = Its MP3 at { $kbps } kbps
app-listen-prepare = Prepare
app-listen-preparing = Preparing…
app-listen-free = Listen to them as often as you want: A is this track, and B is { $other }.
app-listen-mp3-name = its MP3 at { $kbps } kbps
app-listen-stop = Stop
app-listen-volume = Volume
app-listen-converted = Both are heard at { $khz } kHz. What has another rate is converted.
app-listen-levelled = The louder one is turned down to the other.
app-listen-start-test = Start the blind test
app-listen-change = Choose something else
app-listen-test-help = In each round, X is A or B by lot. Say which one. You will know how it went at the end.
app-listen-round = Round { $n } of { $rounds }
app-listen-x-is-a = X is A
app-listen-x-is-b = X is B
app-listen-leave = Leave the test
app-listen-score = { $right ->
    [one] You were right once out of { $rounds }.
   *[other] You were right { $right } times out of { $rounds }.
}
app-listen-chance = Someone who guesses does as well or better { $percent } % of the time.
app-listen-told = You tell them apart in this passage, with this equipment.
app-listen-maybe = You probably tell them apart. Another test would make it surer.
app-listen-not = This does not show that you tell them apart. It does not prove that there is nothing to hear, either.
app-listen-again = Another test
app-listen-lost = The sound device stopped answering.
listen-error-channels = Only tracks with one or two channels can be compared.
listen-error-short = The passage is shorter than a second.
listen-error-silence = The passage is silent. Choose another one.
listen-error-rate = Only tracks at 32, 44.1 or 48 kHz can be compared with their MP3. Compare it with another track.
listen-error-strange = One of the files declares a sample rate, or holds a level, that no sound has.
listen-error-crashed = The two sounds could not be prepared because of an error in the application.
listen-error-different = They do not seem to be the same recording, or they start more than two seconds apart.
listen-error-encoder = The MP3 could not be made: { $error }
listen-error-no-device = There is no sound device.
listen-error-device = The sound device does not work: { $error }
