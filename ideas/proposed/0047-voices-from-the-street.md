---
title: Voices from the street after each decision
kind: ui
size: S
source: design-doc
priority: P1
---

## Why
Factions are bars with names. After a choice the player sees "Workers −4"
but never a worker. Two or three short vox pops (a docker, a farmer, a
student) with a small pixel portrait make decisions land on people, which
is pillar 2.

## What
- **Content:** per-faction line pools in `world.toml` or a new
  `content/voices.toml`, keyed by mood (pleased, angry, worried), plus
  optional per-dilemma lines that override them.
- **GUI:** on the report card, show 2–3 voices from the factions that moved
  most, picked with the game's seeded RNG (exposed by `sim` for
  determinism), each with a generated portrait.
- Validator: every faction has lines for every mood.

## Files
New `content/voices.toml`, `crates/sim` (loading + validator + a
deterministic pick helper), the report widget in `crates/game`. Reuses the
portrait generator from the ministers' work.

## Done when
- Screenshot of a report card with voices.
- `scripts/check.sh` passes.
