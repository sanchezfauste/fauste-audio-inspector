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
README and link the releases instead, with a badge and a **Download** link as in
Fauste Player. The website changes by itself.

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
command), the README, `LICENSE`, `NOTICE`,
and in `licenses/` the notices of the fonts, the icons and every Rust library
(`cargo-about`, from `about.toml` and `about.hbs`). A `.sha256` file goes with
each archive.

## Installers

They are made from the folder of the archives. All bring both programs and the
licences. The `.msi` and the `.dmg` leave out the README. The guide is on the
website.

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

[sanchezfauste.com/fauste-audio-inspector](https://sanchezfauste.com/fauste-audio-inspector/) is made
as that of Fauste Player: a landing page, a privacy policy and the user guide.
It loads nothing from other places and sets no cookies.

```sh
scripts/site/build.sh                        # to target/site
scripts/site/check-links.sh target/site
scripts/site/check-translations.sh target/site
python3 -m unittest discover -s scripts/site/tests -p 'test_*.py'
node --test 'scripts/site/tests/*.test.js'
```

- **The landing page and the policy** are `site/index.html` and
  `site/privacy.html`, filled by `scripts/site/landing.py` with the texts of
  `site/locales/<lang>.toml`. `en.toml` is the source. A pull request that
  changes a text there updates every other file too, with the `[source-hash]`
  that `python3 scripts/site/landing.py hash` prints; the check fails otherwise.
- **The guide** is an mdBook of `docs/user` (`docs/book.toml`; the version is
  pinned, with its checksum, in `scripts/site/mdbook.sh`).
- **The downloads** are the files of the latest release, which `build.sh` asks
  `gh` for. While there is none, the page says so and leads to
  "Build from source".
- **Publishing.** The `pages` workflow builds and checks it on every pull
  request that touches it, publishes it from `master`, and again after a
  release. It does not wait for the first release. *Settings › Pages* has
  **GitHub Actions** as its source.

### The screenshots

`scripts/site/screenshots.sh` takes those of the README and the guide in the
real window, on a virtual X server. Its album does not exist:
`scripts/site/songs.py` computes the sound, so there is no recording in it. The
scene is `crates/fi-app/examples/screenshots.rs`, which presses the buttons by
their names and so works in every language.

- **`docs/images` holds the English set**, and nobody retakes it by hand. When a
  change of the window reaches `master`, the `screenshots` workflow takes them,
  keeps those that differ (`compare-screenshots.sh`) and opens or updates the
  pull request "docs: retake screenshots". Look at the images before merging.
- **It needs a permission:** *Settings › Actions › General › Allow GitHub Actions
  to create and approve pull requests*, or a secret `SCREENSHOTS_TOKEN` with
  write access to contents and pull requests. Without the secret, close and
  reopen its pull request to start CI.
- **The published site has a set for each language**
  (`localized-screenshots.sh`). On a pull request only the Spanish one is taken.

### The guide in other languages

The English guide in `docs/user` is the only source: pull requests change English
only. The translations are made with AI and made again before each release, never
edited by hand in between, except for the links to an image that moves.

- `docs/i18n/<lang>/` mirrors `docs/user`: the same files, the same entries in
  `SUMMARY.md`, the English ids of the headings (`{#id}`), and image links one
  level deeper (`../../images/…`).
- `translation.toml` holds the names of the language and the book,
  `source-commit` (the commit of `master` whose guide was translated),
  `source-version`, and the notice that every translated page shows.
- `docs/book-assets/` adds that notice and the globe button. An English page
  sends a visitor to their language unless they chose another one before
  (`localStorage`, `fauste-audio-inspector-guide-language`). Links to English carry
  `?lang=en`. Without JavaScript nothing moves.
- `check-translations.sh` compares each translation with `docs/user` at its
  `source-commit`, not at `HEAD`, so a change of the English guide stays green.

### Making the translations again

On a `docs/…` branch from an up-to-date `master`, before merging the release pull
request:

1. `python3 scripts/site/guide.py changed [<lang>…]` lists the English pages
   changed since each translation.
2. Translate them from `docs/user` at the commit the branch starts from. Keep
   code, keys, paths and links as they are. Use the exact texts of
   `crates/fi-text/locales/<tag>/main.ftl` for everything that the window shows.
   Give every heading below the title the id of its English one.
3. Set `source-commit` to that commit and `source-version` to
   `git describe --tags --always` of it, also in the notice of `README.md`.
4. Build and check, as above, and look at the pages.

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
