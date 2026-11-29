---
title: Seasons and national mood outside the window
kind: ui
size: S
source: design-doc
priority: P2
depends_on: [0051, 0045]
---

## Why
A quarter is an abstract tick. Showing it as a season (snow in Q1, summer
in Q3) and letting the view outside reflect the country's mood (calm
streets, protests, smoke) gives the player an at-a-glance feel for how
things are going without reading a number.

## What
- A small pixel-art window scene: the capital skyline in four seasonal
  palettes.
- Overlays driven by meters: rain or grey sky when Stability is low,
  protest banners when a faction is very angry, an election poster in the
  last quarter of a term, fireworks on a win.
- Pure view logic in `crates/game`; no sim change.

## Files
`crates/game` (new widget, art). Sits inside the 0045 scene but can ship
first as a panel in the top bar. **Depends on 0051**.

## Done when
- Screenshots of four seasons and a low-stability state.
- `scripts/check.sh` passes.
