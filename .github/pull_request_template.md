## What and why

<!-- One paragraph: the change and the reason. Link the spec and plan. -->

## How it was verified

<!-- Tests added (watched failing first), manual checks, platforms. -->

## Checklist

- [ ] Conventional Commit title; commits explain *why*
- [ ] `cargo fmt`, `cargo clippy -D warnings` and `cargo test --workspace` green locally
- [ ] New behaviour has tests that failed before the change
- [ ] Docs match the change: README, `docs/technical/`, spec/plan, `CLAUDE.md`
- [ ] No audio or track names from a private collection; fixtures are synthetic or freely licensed
- [ ] No names of other audio analysis applications anywhere
- [ ] CI green on Linux, Windows and macOS
