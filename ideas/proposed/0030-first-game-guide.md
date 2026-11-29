---
title: A guided first game
kind: ui
size: S
source: playtest
priority: P2
---

## Why
A new player meets ten meters, eight ministers, a projected vote, factions
with hidden weights and a lean they can't see, all on the first screen. The
title screen says nothing about how to win. Steam players decide in the
first ten minutes whether to keep playing.

## What
- The first three quarters of a player's first game show short, skippable
  notes pointing at one thing at a time: the meters and fail lines, the
  ministers for and against, the projected vote and factions, and the
  chronicle ("because of …").
- A "How to play" page from the title screen.
- Hover text on every meter and faction (the descriptions already exist in
  `world.toml`) and on the projected vote, explaining how it's calculated.
- Remember "seen the guide" in the same settings as 0018.

## Files
`crates/game` only (new guide module, title screen, meters panel). Text
lives in `content/` (e.g. `content/guide.toml`) so it can be edited without
code. Light overlap with 0018 (settings) and 0022 (meters panel).

## Done when
- Screenshots of each guide step.
- The guide can be skipped and doesn't return.
- `scripts/check.sh` passes.
