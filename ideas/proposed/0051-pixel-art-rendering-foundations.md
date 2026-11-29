---
title: Pixel-art rendering foundations
kind: ui
size: S
source: design-doc
priority: P0
---

## Why
Several ideas add pixel art (ministers already on main, the title splash,
the election map, the desk scene, seasons, newspapers). Without shared
rules each will scale, filter and load art differently, and pixel art
blurs or shimmers at non-integer scales and on hi-DPI screens.

## What
- An `assets` module in `crates/game`: load PNGs from
  `crates/game/assets/` (embedded with `include_bytes!` for release),
  nearest-neighbour filtering, and integer scaling picked from the window
  size and UI scale.
- One shared palette (`style.rs`) all art uses, with a colourblind variant
  hook for 0035.
- A short `docs/ART.md`: base resolution, palette, file naming, sprite
  sheet layout, and how to add new art.
- Move the existing minister portraits onto it.

## Files
`crates/game` (new `assets.rs`, `style.rs`, portraits), `docs/ART.md`.
**Do before 0045, 0046, 0031's splash and 0015's map.**

## Done when
- Portraits stay crisp at 100%, 150% and 200% UI scale (screenshots).
- `scripts/check.sh` passes.
