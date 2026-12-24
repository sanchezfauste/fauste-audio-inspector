# Release process

## The condition for the first release

Spec §6.1: before the first public release, the detectors must have been
measured on `verified` recordings by several artists, including classical,
jazz, acoustic or vocal, electronic and pre-1980 ones. **The maintainer
decides** when that is met. Until then nothing is published, and the
`release-please` workflow does nothing because its manifest does not exist.

To switch releases on, the maintainer checks the
[calibration](calibration.md) against that list, and adds the manifest through
a pull request:

```sh
echo '{".":"0.0.0"}' > .release-please-manifest.json
```

From then on the file belongs to release-please, like `CHANGELOG.md`, and
nobody edits it by hand.

## How a release happens

1. Commits land on `master`. Their
   [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)
   types decide the version ([SemVer](https://semver.org)): before 1.0.0, a
   feature or a breaking change raises the minor version and a fix the patch.
   The first release is 0.1.0.
2. release-please keeps a pull request open, `chore: release X.Y.Z`, with the
   version in `Cargo.toml`, `Cargo.lock` and `fuzz/Cargo.lock`, and the
   changelog. CI checks on every change that this keeps `--locked` builds
   working (`scripts/check-release-bump.sh`). A new crate needs its entry in
   `release-please-config.json`.
3. Merging it tags `vX.Y.Z`, creates the GitHub release, and builds and
   attaches the archives in the same run.

Pull requests opened with the default token do not start CI. Close and reopen
the release pull request to run it, or add a secret `RELEASE_PLEASE_TOKEN`
with write access to contents and pull requests.

## Archives

| Target | Built on | Archive |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Ubuntu 22.04 (glibc 2.35) | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows | `.zip` |
| `x86_64-apple-darwin` | macOS | `.tar.gz` |
| `aarch64-apple-darwin` | macOS | `.tar.gz` |

Each holds `fauste-audio-inspector` (the window), `fauste-inspect` (the
command), the README, the user guide in both languages, `LICENSE`, `NOTICE`,
and in `licenses/` the notices of the fonts, the icons and every Rust library
(`cargo-about`, from `about.toml` and `about.hbs`). A `.sha256` file goes with
each archive.

They are not signed, so Windows and macOS warn when they are first opened.
Signing and installers belong to Phase 5 of the roadmap.

## Trying it without publishing

```sh
scripts/package-release.sh x86_64-unknown-linux-gnu   # needs cargo-about
```

The `release-build` workflow does the same on every system when it is started
by hand, or by a pull request that touches the packaging. It keeps the
archives for seven days as artifacts of the run and publishes nothing.
