# Architecture

## Crates

| Crate | Responsibility | State |
|---|---|---|
| `fi-model` | Domain types and pure rules: streams, faults, integrity, evidence, verdicts | built |
| `fi-decode` | Exact decoding on symphonia | built |
| `fi-dsp` | Windows, spectra, the transforms of lossy codecs | built |
| `fi-analysis` | Detectors, the single-pass analysis, the job pool | built |
| `fi-calibration` | Developer tool: lossy versions of reference recordings, and how the detectors do on them | built |
| `fi-text` | Fluent messages, reports as sentences | built |
| `fi-cli` | The `fauste-inspect` binary | built |
| `fi-app` | The window, on egui | built |

Dependencies point one way: `{fi-cli, fi-app} → fi-text → fi-analysis →
{fi-decode, fi-dsp} → fi-model`. `fi-calibration` stands beside `fi-cli` and
is never shipped. `fi-model` depends on no other workspace crate and does no
I/O.

## Principles

- **Nothing is hidden.** The decoder keeps every channel and every sample as
  stored, and reports what it could not read.
- **Rules are pure.** What a measurement means is decided in `fi-model`,
  without audio, so each rule has its own test.
- **One pass.** A file is decoded once, in blocks; memory does not grow with
  its length.

## The window

- **`session`** holds the tracks and hands them to the job pool. It knows
  nothing of egui. A thread walks the folders; results come back through a
  channel that `update` empties once a frame and never waits for.
- **`ui`** only shows what the session holds. Whatever may wait (dialogs,
  spectrograms, saving, opening a link) runs in a thread of its own.
- **Spectrograms** are computed when a track is chosen: at most 1024 columns
  for the whole track, and again for the part on show once a zoom has been
  still for 150 ms. A newer request cancels the older. They are not kept.
- **Files of its own.** `settings.toml`, `window.ron` (size and place of the
  window) and `logs/` (one file a day, seven kept) live in the local data
  folder of the user, or in `FAUSTE_INSPECTOR_HOME`. A setting that cannot be
  read is its default. Logs hold the paths of files that could not be analysed.
- **Linux.** On a Wayland desktop the window goes through XWayland where there
  is one, because winit receives no dropped files on Wayland. Letters that
  Inter lacks come from the fonts of the system.
