---
title: The yearly budget room
kind: mechanic
size: M
source: design-doc
priority: P3
---

## Why
Prototype C in `docs/PROTOTYPES.md`: once a year, set a few policy sliders
(tax, welfare, defence, infrastructure) that drive the per-quarter drift.
Policy then creates the pressures that dilemmas test, instead of every
meter only moving when a card is played. It's the main strategic layer the
game lacks.

## What
- **Content:** `[[policies]]` in `world.toml`, each with 3–5 levels and the
  per-turn drift for each level (e.g. high welfare: workers +1/qtr,
  treasury -2/qtr).
- **Sim:** policy levels in `GameState`; `advance()` applies their drift;
  a change is allowed once a year. Bots get a simple policy rule so the
  balance runs still mean something. Schema field, validator check, tests.
- **GUI:** a budget screen at the start of each year with sliders and the
  projected drift per meter.
- This may replace the existing `budget_review` dilemma; decide during
  the work.

## Files
`content/world.toml`, `crates/sim` (content schema, `game.rs`,
`balance.rs`), a new budget screen in `crates/game`. **Clashes with 0016 and
0023** (all add to `GameState` and the meters view): do one at a time.
Expect large balance shifts, so re-check every band.

## Done when
- Tests cover drift from policies and the once-a-year rule.
- Screenshot of the budget screen.
- `scripts/check.sh` passes without loosening `balance.toml`.
