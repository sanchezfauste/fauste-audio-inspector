# Phase 7: A Website and a Guide like those of Fauste Player — Design

Status: **Approved** (2026-12-25). The maintainer asked for the landing page, for documentation generated as in Fauste Player, for a README with the same structure, for pictures in the documentation, and for whatever else is missing for both to look like sibling projects.

## 1. What it adds

- **A website that is live:** `https://sanchezfauste.com/fauste-audio-inspector/`, with a landing page, a privacy policy and the guide.
- **The guide as a book** (mdBook), a page for each subject, with pictures, a search and a language menu.
- **Ten translations** of the guide and the website, one for each language of the window.
- **Pictures of the real window**, taken by a script in every language, and taken again by CI when the window changes.
- **The README, `CONTRIBUTING.md`, the pull request template and the technical pages** with the structure of those of Fauste Player.

## 2. Approaches considered

- **Keep the own generator and add to it.** Less change, but two ways to do the same thing in two sibling projects.
- **The scripts of Fauste Player, adapted** ← chosen. The same commands, files and rules in both. What is only for stores and Android is left out.
- **A shared repository for both.** One copy, but it would change Fauste Player, which this project does not do.

## 3. Decisions

- **The website does not wait for the first release.** Without one it says that there is no version to download and leads to the instructions for building it. This replaces §1 and §6 of the design of Phase 5.
- **Releases still wait** for the calibration and for the maintainer (main design, §6.1).
- **The English guide is the only source.** Translations are made again before each release, and each page says that a machine translated it.
- **The packages carry no guide**, only the README, as those of Fauste Player.
- **No store badges**, no coverage badge and no release badge until there is something behind them.
- **The landing page says what the program cannot tell**, next to what it does: evidence, not certainty.
- Nothing is loaded from other places; no cookies and no counters.
- The pictures show an album whose sound is computed.

## 4. Acceptance

- `scripts/site/build.sh` makes the site; no link in it is dead; every translation has the same pages and headings as the English guide.
- Two runs of `screenshots.sh` give the same pictures.
- The site can be used on a phone and without JavaScript.

## 5. Plans

1. The website, the guide and the README in English, with the workflows.
2. The translations.
