# AGENTS.md

The canonical guide for AI agents working on this repository is
**[`CLAUDE.md`](CLAUDE.md)**. Read it before changing anything; this file only
repeats the essentials for agents that do not follow links.

- English for all code, comments, docs, specs, plans and commits; answer the
  maintainer in their language.
- Never name other audio analysis or inspection applications anywhere.
- Evidence, not certainty: no statement without a measurement behind it, and
  no "probability of being fake".
- Originals are opened read-only. No network. Reference audio is never
  committed.
- No `unsafe`. No `unwrap`, `expect` or `panic` outside tests.
- Test first (TDD). Before committing, run `cargo fmt --all`,
  `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo test --workspace`.
- Conventional Commits and SemVer; every change goes through a pull request.
- Keep the documentation in step with behaviour.

If this file and `CLAUDE.md` ever disagree, `CLAUDE.md` wins; fix this file.
