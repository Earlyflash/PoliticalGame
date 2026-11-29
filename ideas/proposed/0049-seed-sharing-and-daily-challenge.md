---
title: Shareable seeds and a daily challenge
kind: mechanic
size: S
source: design-doc
priority: P3
depends_on: [0031, 0039]
---

## Why
The sim is fully deterministic, which is a gift: two players with the same
seed face the same country. That makes a "daily challenge" (everyone plays
today's seed) and "beat my score on seed X" cheap to build and good for
replay and community.

## What
- New game → "Enter a seed" or "Daily challenge" (seed derived from the
  date in `crates/game`, never in `sim`).
- Show the seed on the game-over screen with a copy button and a
  one-number score (e.g. terms served × final vote share).
- Store the best score per daily seed in the 0039 profile.

## Files
`crates/game` (title menu, game-over). Pairs with 0031 (main menu) and 0039
(profile). No sim change.

## Done when
- Two launches with the same seed give the same first dilemma.
- Screenshot of the seed and score on game over. `scripts/check.sh` passes.
