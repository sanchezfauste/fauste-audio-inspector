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
| `fi-app` | The egui application | plan 5 |

Dependencies point one way: `fi-cli → fi-text → fi-analysis →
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
