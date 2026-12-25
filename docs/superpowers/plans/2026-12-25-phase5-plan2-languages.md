# Phase 5, plan 2: Languages — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** the window, the command and the reports in the eleven languages of Fauste Player.

**Architecture:** one Fluent file for each language in `fi-text/locales`, and one entry in `LOCALES`. No code knows a language: what a language needs is in its file.

**Tech Stack:** Fluent, as before. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-25-phase5-version-1-design.md` §4.

## Global Constraints

- `en-US` is the source. Every file has the same messages, with the same variables and in the same order.
- No text says that a file is false, in any language, nor that a result is certain when it is not.
- The languages: `ca-ES`, `de-DE`, `en-US`, `es-ES`, `eu-ES`, `fr-FR`, `gl-ES`, `it-IT`, `nl-NL`, `pl-PL`, `pt-PT`, each listed by its own name.

## Review Focus

- A count that a language says differently: 0 in French, 2 and 22 in Polish.
- A technical term that is never found in the sentences of a language, because it is declined there: it would lose its explanation in silence.
- A text that is too wide for the smallest window or the picture.
- A letter that the font of the window lacks.
- A sentence that says more than the English one: "false", "proof", "certain".

---

### Task 1: The files and their tests

**Files:** `crates/fi-text/locales/<tag>/main.ftl`, `crates/fi-text/src/lib.rs`, `crates/fi-text/tests/it/locales.rs`, `crates/fi-app/tests/it/window.rs`

- [x] Tests, seen failing first: `the_languages_are_those_of_fauste_player`; `no_text_uses_a_forbidden_word` with the words of each language; `every_count_is_said` (0, 2, 5 and 22 in every message that counts); `no_sentence_loses_its_terms`; `no_finding_is_called_a_proof`; `polish_has_all_of_its_plurals`; `every_term_is_in_some_text`; `the_font_has_every_letter`; and `everything_fits_in_the_smallest_window` in every language.
- [x] The files, with the comments and the order of the English one.
- [x] `feat(text): speak eleven languages`

### Task 2: Documents

- [x] README, both guides (which languages, that a machine wrote them, and how to correct one), the main spec §1.1, `CLAUDE.md`, `CONTRIBUTING.md` if it speaks of languages.
- [x] Look at the window in German and Polish, the longest ones.
