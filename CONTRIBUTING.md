# Contributing

Thank you for helping. This page is the short version; [`CLAUDE.md`](CLAUDE.md)
has the full rules, which apply to people and agents alike.

## Workflow

1. **Discuss first** for anything beyond a small fix: open an issue with the
   *Feature request* template. Behaviour changes update the
   [design spec](docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md).
2. **Branch** from `master`: `feat/<topic>`, `fix/<topic>`, `docs/<topic>`.
3. **Test first.** Write the failing test, watch it fail for the right
   reason, then make it pass. A bug fix starts with a test that reproduces it.
4. **Check locally:**
   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo deny check        # when dependencies change
   ```
5. **Update the docs** in the same PR: README, the user guide
   (`docs/user/`, in English), the technical docs (`docs/technical/`), the spec
   when behaviour changes, and `CLAUDE.md` when the workflow changes.
6. **Commit** with [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
   Enable the hook with `git config core.hooksPath .githooks`.
7. **Open a PR.** Its title is a Conventional Commit too. It is merged once
   CI is green on Linux, Windows and macOS.

## Reporting a wrong result

A genuine recording reported as suspicious is the most useful report there
is. Say what the application showed and how you know the origin of the file
(for example, a CD you ripped yourself). **Do not attach copyrighted audio.**

## Code rules

- English everywhere in code, comments, docs and commits, with established
  names for concepts.
- No `unsafe`, and no `unwrap`, `expect` or `panic` outside tests.
- Never repair or hide damage in a file: report it with its position.
- Never commit audio unless it is synthetic or freely licensed.
- Every text that a person sees goes into `crates/fi-text/locales/en-US/main.ftl`
  (the source) and every other language.
- Never name other audio analysis or inspection applications.

## Licence of contributions

Fauste Audio Inspector is licensed under the GNU General Public License
version 3 or (at your option) any later version, with the attribution term
in [`NOTICE`](NOTICE). By submitting a contribution you agree that it is
distributed under the same licence.

## Releases

There are none yet. The maintainer decides when they start; see
[Release process](docs/technical/release-process.md).
