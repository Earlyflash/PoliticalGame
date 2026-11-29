---
title: Make all interface text translatable
kind: ui
size: M
source: human
priority: P3
---

## Why
Dilemmas already live in TOML, but every button, label and message in the
GUI is written in Rust. Pulling it out now is cheap; doing it after release
is not. It opens the door to other languages later.

## What
- Move all GUI strings into `content/lang/en.toml` (or Fluent `.ftl`
  files), looked up by key. Missing keys fall back to English and are
  logged in debug builds.
- Allow content to be overlaid per language (`content/lang/<code>/dilemmas/`
  replacing `text`, `label`, `outcome`, `why` and advice by dilemma id).
  The validator checks that a translation's ids match the English ones.
- A language choice in the options screen (0032). Fonts must cover accented
  letters.
- No translations in this idea, only the plumbing.

## Files
`crates/game` (every screen and widget), `crates/sim/src/content.rs` and
`validate.rs` (overlay loading + checks + test), new `content/lang/`.
**Touches every GUI file**, so run it alone, ideally early, before more UI
work lands.

## Done when
- No user-facing English string literals remain in `crates/game`
  (a test or lint can grep for them).
- A tiny test translation shows up in a screenshot.
- `scripts/check.sh` passes.
