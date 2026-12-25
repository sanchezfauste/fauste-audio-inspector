# Testing

```sh
cargo test --workspace                    # no audio device or display needed
cargo test -p fi-decode --test it faults::  # one test file
```

## Layout

Each crate has one integration test binary, `tests/it/main.rs`, with one
module per topic. Pure rules in `fi-model` have one test each.

## Test audio

- **Written by the tests.** `tests/it/support/` in `fi-decode` has a WAV
  writer and an uncompressed FLAC writer. The FLAC writer knows where each
  frame starts, so a test damages a known frame and expects its exact
  position.
- **Unusual healthy files.** `tests/it/healthy.rs` collects files that are
  whole but odd (tags at the end, unknown length, several streams). None may
  be called damaged. A false alarm found later gets its test there.
- **Synthetic music and a simulated codec.** `tests/it/support/` in
  `fi-analysis` writes notes over noise, and codes them with a real MDCT and
  rounding, so that the right answer of each detector is known.
- **The window** runs without a display (`egui_kittest`). Its tests click and
  read what a screen reader is told, so they also check that it is told.
- **The website.** Its scripts have tests in `scripts/site/tests` (Python and
  Node), which the `pages` workflow runs. See
  [Website](release-process.md#website).
- **Coverage.** CI runs the whole suite, and then a second time to measure
  coverage without the heaviest tests of `fi-analysis`: counting every step
  makes the transforms over twenty times slower. A new test that analyses
  many seconds of audio goes on that list in `ci.yml`. The tests of the window
  use 88.2 kHz audio instead, where the heaviest detector has nothing to do.
- **Fixtures.** `crates/fi-decode/tests/fixtures/` holds half a second of a
  synthetic signal in every format. Its README has the commands that made it.
- **Reference recordings** are never committed (spec §6.1).

## Fuzzing

`fuzz/` is a workspace of its own with one target, `decode`: any bytes must
give a result or a named error. The fixtures are its seeds. The `fuzz`
workflow runs it for five minutes every night.

```sh
cd fuzz && cargo +nightly fuzz run decode corpus/decode \
  ../crates/fi-decode/tests/fixtures -- -max_total_time=60
```

## Checking against your own files

```sh
cargo run --release -p fi-decode --example integrity -- <files or folders>
```

It prints one line per file. For FLAC, the reference tool must agree:
`flac -ts <files>`.

## Disk space

Cargo never deletes what it built before, and `target/` grows by gigabytes a
day. `scripts/prune_target.py` deletes the executables and incremental caches
that no build has written for an hour, and all that belongs to crates that no
build has used for two days. It touches nothing else, and what is missing is
built again when it is needed. `--minutes` and `--days` change the times.

With the git hooks on, `pre-push` runs it when `target/` is over 10 GB.
