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

In the same pull request, take the banner "nothing to install yet" out of the
README and link the releases instead.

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
   attaches the archives and the installers in the same run.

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
| `aarch64-unknown-linux-gnu` | Ubuntu 22.04 (glibc 2.35) | `.tar.gz` |

Each holds `fauste-audio-inspector` (the window), `fauste-inspect` (the
command), the README, the user guide in both languages, `LICENSE`, `NOTICE`,
and in `licenses/` the notices of the fonts, the icons and every Rust library
(`cargo-about`, from `about.toml` and `about.hbs`). A `.sha256` file goes with
each archive.

## Installers

They are made from the folder of the archives. All bring both programs and the
licences. The `.msi` leaves out the README, and the `.dmg` the README and the
guides: they are on the website.

| System | Script | Packages | How they are tried |
|---|---|---|---|
| Linux, x86_64 and aarch64 | `scripts/package/linux.sh` | `.deb`, `.rpm`, `.AppImage` | `try-linux.sh`, in containers of Ubuntu 22.04 and Fedora |
| Windows, x86_64 | `scripts/package/windows.sh` | `.msi` (WiX 3) | `try-windows.ps1` |
| macOS, both processors | `scripts/package/macos.sh` | `.dmg` | `try-macos.sh` |

Trying one installs it, reads a file with `fauste-inspect`, opens the window,
and checks that removing it leaves nothing behind.

- The `.msi` is for the person alone and asks for no administrator. Its
  `UpgradeCode` and the `Guid` of its parts never change. A new file to install
  needs its own part, with a new `Guid`. Windows knows no pre-releases, so
  `1.0.0-rc.1` is `1.0.0` to it, and any build replaces another of the same
  number.
- In the `.deb` and the `.rpm`, `1.0.0-rc.1` is `1.0.0~rc.1`, which comes before
  `1.0.0`.
- The icons in `packaging/icons` are drawn from `crates/fi-app/assets/icon.svg` by
  `scripts/package/icons.sh`.
- appimagetool, and the runtime that it puts at the start of the AppImage, are
  downloaded in fixed versions and checked before use.
- They are not signed. The macOS program has an ad-hoc seal: without it, the
  system would call it damaged instead of asking. The workflow says it in the
  notes of each release, with a link to the guide.

## Website

`scripts/site/build.py` makes it from `site/` and the user guide, in English and
Spanish, and fails when a link leads nowhere or a page would load something from
another place. The `pages` workflow does it on every pull request that touches
them. It publishes from `master` only when `.release-please-manifest.json`
exists, and again after each release, so that the links lead to the new files.

Before the first release, the maintainer chooses **GitHub Actions** as the
source in *Settings › Pages* of the repository.

```sh
pip install -r scripts/site/requirements.txt
python3 scripts/site/build.py dist/site          # with a version, as after its release
scripts/site/pictures.sh                         # take the pictures again, and commit them
```

The pictures show an album that `scripts/site/songs.py` computes: there is no
recording in it.

## Trying it without publishing

```sh
scripts/package-release.sh x86_64-unknown-linux-gnu   # needs cargo-about
scripts/package/linux.sh x86_64-unknown-linux-gnu     # also cargo-deb and cargo-generate-rpm
OLDEST=ubuntu:rolling scripts/package/try-linux.sh    # needs docker
```

A program wants the glibc of the system it was built on, or a newer one: hence
`OLDEST`, when that is not Ubuntu 22.04.

The `release-build` workflow does the same on every system when it is started
by hand, or by a pull request that touches the packaging. It keeps the
archives and the installers for seven days as artifacts of the run and publishes nothing.
