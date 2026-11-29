---
title: Toggle to hide the exact statistics
kind: ui
size: S
source: human
---

## Why
Every meter shows an exact number, so play can feel like optimising a
spreadsheet. A real leader doesn't know their approval to the point. Paul
wants less obvious statistics, behind a toggle for now so both can be
playtested (like the existing "Advisor estimates" toggle).

## What
- A "Hidden stats" setting (title screen and `--hidden-stats` flag). When
  on, meters show words and a rough bar ("Treasury: strained",
  "Rural Calder: restless") instead of numbers. Thresholds come from the
  fail lines and from `world.toml`.
- Optional labels per meter in `world.toml` (e.g. `bands = ["collapsing",
  "strained", "steady", "healthy"]`), with a schema field, a validator
  check and a test.
- The sim is unchanged: this is a view setting.

## Files
`crates/game` meters panel and settings; maybe `content/world.toml` and the
schema in `crates/sim/src/content.rs`. **Pairs with 0023 (polls)**: polls
are how you learn the hidden numbers, so build this first. Run after the
GUI split (PR #8).

## Done when
- Screenshots with the toggle on and off.
- `scripts/check.sh` passes.

## Outcome
Done in `feat/hidden-stats`. A `View` settings struct in `crates/game`
holds "Advisor estimates" and "Hidden stats" (title screen, top bar,
`--hidden-stats`). With it on, meters show a band word and a stepped bar,
deltas show as ▲/▼ (1–3 arrows by size), and the projected vote becomes
ahead / too close to call / behind. Bands split the range evenly from the
fail line (or `min`) to `max`; `sim::content::band_index` is pure so 0023's
noisy polls can reuse it. `bands` is an optional per-meter list in
`world.toml` (2–6 distinct words, validated, tested); defaults live in
`STAT_BANDS`, `FACTION_BANDS` and `CABINET_BANDS`. The sim itself is
unchanged, so balance numbers are identical. Not persisted between launches
yet: that belongs with the options screen (0032).
