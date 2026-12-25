# Phase 5, plan 4: Website — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** a page that says what the program does and what it does not, with the guide and the downloads, ready for the day that releases are switched on.

**Architecture:** `scripts/site/build.py` fills two templates with the texts of each language and turns the guide into HTML; it is the only build step, and it checks its own result. The `pages` workflow runs it and publishes.

**Tech Stack:** Python with markdown-it-py; no script in the pages but the one that chooses the language.

**Spec:** `docs/superpowers/specs/2026-12-25-phase5-version-1-design.md` §6.

## Global Constraints

- No cookies, no counters, nothing loaded from other places.
- Pictures of synthetic sound only.
- Published only when `.release-please-manifest.json` exists.
- The page says of the program only what the program says of itself.

## Review Focus

- Before the first release: no link to a file that is not there.
- A visitor whose browser speaks neither language, or runs no scripts.
- A narrow screen, a keyboard and a screen reader.
- A heading of the guide that changes its name, with links to it.

---

### Task 1: The site

- [x] `test_build.py`: dead links, missing parts and foreign loads are found; the names of the downloads are those of the packaging scripts.
- [x] `site/`, `scripts/site/build.py`, `songs.py`, `pictures.sh`.
- [x] `feat: add the website`

### Task 2: The workflow and the documents

- [x] `pages.yml`; `release-please.yml` calls it after a release.
- [x] `docs/technical/release-process.md`, README, `CLAUDE.md`.
- [x] `ci: build and check the website`
