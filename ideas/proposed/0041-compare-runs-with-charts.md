---
title: Charts to compare your runs
kind: ui
size: S
source: human
priority: P3
depends_on: [0016, 0039]
---

## Why
Paul's idea: graphs of final performance so you can compare runs. With
meter trends (0016) and career stats (0039) there's data for one run and
totals across runs, but no way to see this run against your others.

## What
- **This run:** a line chart of every meter and the projected vote over
  the quarters, with elections and resignations marked. Uses the per-turn
  history from 0016.
- **Compared:** final meters, vote share, turns survived and lean for the
  last N runs, as bars or a radar chart, with this run highlighted;
  choose two runs to overlay their vote lines.
- Saved run summaries go in the 0039 profile file. Charts with
  `egui_plot`.

## Files
`crates/game` (game-over tab, career screen). **Depends on 0016** (meter
history) **and 0039** (profile of past runs); shares the game-over screen
with 0017 and 0040.

## Done when
- After three seeded autoplay games, screenshots of the single-run and
  comparison charts.
- `scripts/check.sh` passes.
