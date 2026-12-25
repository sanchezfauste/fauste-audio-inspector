# Architecture

## Crates

| Crate | Responsibility | State |
|---|---|---|
| `fi-model` | Domain types and pure rules: streams, faults, integrity, evidence, verdicts | built |
| `fi-decode` | Exact decoding, on symphonia and others | built |
| `fi-dsp` | Windows, spectra, the transforms of lossy codecs, the checksums of rips | built |
| `fi-analysis` | Detectors, the single-pass analysis, the job pool | built |
| `fi-calibration` | Developer tool: lossy versions of reference recordings, and how the detectors do on them | built |
| `fi-album` | A folder as an album: its rip logs and checksums against its audio, and the tracks unlike the rest | built |
| `fi-listen` | Two passages that differ only in their sound, the blind test, and the device to hear them | built |
| `fi-text` | Fluent messages, reports as sentences | built |
| `fi-cli` | The `fauste-inspect` binary | built |
| `fi-app` | The window, on egui | built |

Dependencies point one way: `{fi-cli, fi-app} → fi-text → fi-album →
fi-analysis → {fi-decode, fi-dsp} → fi-model`. `fi-calibration` stands beside `fi-cli` and
is never shipped. `fi-listen` needs only `fi-decode`, and only `fi-app` needs it. `fi-model` depends on no other workspace crate and does no
I/O.

## Principles

- **Nothing is hidden.** The decoder keeps every channel and every sample as
  stored, and reports what it could not read.
- **Rules are pure.** What a measurement means is decided in `fi-model`,
  without audio, so each rule has its own test.
- **One pass.** A file is decoded once, in blocks; memory does not grow with
  its length.

## Albums

- **Sums.** The one pass over a file of CD audio also works out its CRC-32, with
  and without zero samples, and its AccurateRip sums. The latter depend on the
  place of the track in the disc, so there is one for each place.
- **Papers** (`.log`, `.accurip`, `.md5`, `.ffp`, `.sfv`) are read by their
  shape, because logs come in the language of whoever made them, and never
  trusted: 4 MiB at most, and any bytes give a paper or an error.
- **Rules** (`fi-model::rip`). Tracks are paired by their sums, not by order or
  tags. A track that matches nothing is said to differ only if it is between two
  that match, or if its place is certain and it lasts what the log says;
  otherwise the paper speaks of a track that is not here. A log is of other
  audio only if it has as many tracks as the album and all could be read.
- **The sum of a whole disc** is combined from those of its tracks, with the
  silence that the log states before the first one.
- Sums of files are kept apart: editing a tag changes a file, not its audio.
- **In the window** folders are looked at one after another in a thread of their own,
  each once its last track is done, and again whenever one of its tracks changes. Only a folder with
  all of its audio files in the list is an album.

## Comparing by ear

`fi-listen` makes two sounds of one length, rate and level, so that only what a
person is asked about differs between them.

- **`passage`** reads a stretch of a file as 32-bit floating point, in two ears.
- **`simulate`** puts it through LAME at a constant bitrate and decodes it with
  `fi-decode`. The delay of the encoder and the decoder, 1105 samples, is taken
  off. The MP3 is a temporary file of the system that is deleted at once.
- **`pair`** lines two editions up by their correlation, up to 2 s apart, and
  refuses them under 0.5. The louder is turned down to the other; both, together,
  if one would pass full scale.
- **`trial`** is the test, without sound: what X is in each of the 16 rounds is
  drawn at the start and never shown. The chance of a result is the binomial one.
- **`mix`** gives the device its samples: it neither allocates nor waits, and
  reads what is wanted from atomic numbers. Every change goes through the same
  fade and the same gap, also from a sound to itself, so that a change says
  nothing of what X is.
- **`output`** is the device of the system, on `cpal`, behind the trait `Sink`: the
  tests of the window give another one.

To try it without a sound, point `ALSA_CONFIG_PATH` to a file whose
`pcm.!default` writes to disk.

## The window

- **`session`** holds the tracks and hands them to the job pool. It knows
  nothing of egui. A thread walks the folders; results come back through a
  channel that `update` empties once a frame and never waits for.
- **`ui`** only shows what the session holds. Whatever may wait (dialogs,
  spectrograms, saving, opening a link) runs in a thread of its own.
- **Spectrograms** are computed when a track is chosen: at most 1024 columns
  for the whole track, and again for the part on show once a zoom has been
  still for 150 ms. A newer request cancels the older. They are not kept.
- **`library` and `cache`.** The list is made again from what was added
  (`list.bin`) and from what its folders hold now, less what was taken off. The
  threads of the pool ask the cache first: one file for each file of audio,
  named by the MD5 of its path, that counts while the size, the time and
  `REPORT_VERSION` are the same. Damaged files and those changed within the
  last 3 s are not kept, nor is anything of the albums. Both kinds of file end in
  their own MD5 (`store`). `cargo run --release -p fi-app --example large`
  measures it: 10,000 tracks come back in 0.2 s (8 cores, SSD).
- **`export`** writes reports (`fi_text::report`, the sections of the command)
  and pictures of 1600 × 900, drawn without egui: `Layout` places the texts and
  `paint` makes the points. `export::place` always gives the ending `.txt` or
  `.png`, so that no choice is a file of audio, and `store::replace` puts a whole
  file in its place. `cargo run --release -p fi-app --example picture` saves one
  without a window.
- **`filter`** says which tracks are on show. They are picked again only when
  the filter or `Session::revision` changes.
- **Files of its own.** `settings.toml`, `list.bin`, `window.ron` (size and place of the
  window) and `logs/` (one file a day, seven kept) live in the local data
  folder of the user, or in `FAUSTE_INSPECTOR_HOME`. The results are in the cache folder of the user, or in `cache/` there. A setting that cannot be
  read is its default. Logs hold the paths of files that could not be analysed.
- **Linux.** On a Wayland desktop the window goes through XWayland where there
  is one, because winit receives no dropped files on Wayland. Letters that
  Inter lacks come from the fonts of the system.
