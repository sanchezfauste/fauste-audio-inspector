# Phase 7, plan 1: The Sibling Site — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** the website, the guide with pictures and the README of this project are made and look like those of Fauste Player.

**Architecture:** the scripts, assets and workflows of Fauste Player, adapted. `landing.py` fills the landing page, mdBook makes the guide, and an example of `fi-app` takes the pictures.

**Tech Stack:** mdBook 0.5.4, Python's standard library, egui, Xvfb, ImageMagick.

**Spec:** `docs/superpowers/specs/2026-12-25-phase7-sibling-site-design.md`

## Global Constraints

- Fauste Player is not modified.
- No recordings, names or paths of a collection in any picture.
- Nothing is loaded from other places.
- Interface words in the guide are those of the window.

## Review Focus

- A landing page without a release, and with one whose files are still being attached.
- The chosen language, on the same origin as Fauste Player.
- A narrow screen, a keyboard, a screen reader, no JavaScript.
- What the guide says of the program that the program does not do.
- The packages, now without the guide.

---

### Task 1: Pictures

- [x] `crates/fi-app/examples/screenshots.rs`, `scripts/site/{songs.py,screenshots.sh,localized-screenshots.sh,compare-screenshots.sh}`.
- [x] A fault that they showed: a damaged FLAC "matched" its list of sums. Test first, in `fi-album`.

### Task 2: The site

- [x] `docs/book.toml`, `docs/book-assets`, `site/`, `scripts/site/`, with their tests. `landing.py downloads` has tests with no release, with an empty one and with all its files.
- [x] `pages.yml`, `screenshots.yml`, `.github/actions/apt-install`.

### Task 3: The guide and the documents

- [x] `docs/user/*.md` in pages, with pictures.
- [x] README; `docs/technical/{ui,persistence,dsp}.md`; release process; `CLAUDE.md`, `CONTRIBUTING.md`, the pull request template, `docs-sync-checker`.
- [x] The packages without the guide.

## Plan 2: The translations

After this one is merged, since `source-commit` is a commit of `master`: `docs/i18n/<lang>` and `site/locales/<lang>.toml` for `ca`, `de`, `es`, `eu`, `fr`, `gl`, `it`, `nl`, `pl` and `pt`.
