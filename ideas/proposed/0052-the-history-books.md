---
title: The history books judge you
kind: mechanic
size: M
source: human
priority: P2
---

## Why
Paul likes this: after each term, and at the end, a fictional historian
writes up your legacy, and rival accounts (an opposition paper, a school
textbook a generation later) remember it differently. Winning the vote
isn't the only score; which story wins matters too. It's also the
payoff for the ministers-as-filter pillar (`docs/DESIGN_PILLAR.md`):
the history books say what was really true.

## What
- **Content:** `content/history.toml` with legacy fragments keyed by flags,
  endings and meter ranges, written in three voices (a sympathetic
  biographer, a hostile opposition paper, a neutral textbook).
- **Sim:** a deterministic `legacy()` that picks and orders fragments from
  `GameState` (the 3–5 most consequential decisions, the ending, and true
  final values). Test: same game gives same text.
- **GUI:** a "History will judge" page at term end and game over, with
  tabs for the three accounts. Fits next to the 0017 recap and 0040 tree.

## Files
New `content/history.toml`, `crates/sim` (`legacy.rs` + validator + test),
`crates/game` game-over screen. Shares the game-over screen with 0017,
0040 and 0041.

## Done when
- Three distinct accounts for a seeded game; screenshot.
- `scripts/check.sh` passes.
