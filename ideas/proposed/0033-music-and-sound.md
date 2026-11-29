---
title: Music and sound effects
kind: ui
size: S
source: human
priority: P2
depends_on: [0032]
---

## Why
The game is silent. A little music and a few sounds make the desk feel
like a place, and mark the big moments (an election, a resignation, a
crisis).

## What
- An audio module in `crates/game` (e.g. `rodio` or `kira`), shared with
  voiced narration (0021).
- Music: a calm theme for the title and desk, and a tense variant chosen
  when a meter is near its fail line or an election is close.
- Effects: UI clicks, page turns for a new dilemma, a stamp when you
  choose, distinct stings for elections, resignations and game over.
- Ambience per scene: office murmur on the desk, rain on the title.
- Original or properly licensed audio only; list sources in
  `assets/audio/CREDITS.md`.
- Volumes come from the options screen (0032).

## Files
`crates/game` (new `audio.rs`), new `crates/game/assets/audio/`. Depends on
0032 for volume; shares the audio module with 0021, so build one first.

## Done when
- Music and at least five effects play and respect the volume settings.
- The game runs normally with no audio device (headless CI).
- `scripts/check.sh` passes.
