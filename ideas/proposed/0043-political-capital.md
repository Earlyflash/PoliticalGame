---
title: Political capital to spend on hard calls
kind: mechanic
size: M
source: design-doc
priority: P3
---

## Why
Overruling ministers always costs confidence, and nothing lets you push
through an unpopular choice "on your authority". A spendable resource,
earned by winning elections and keeping promises and spent to soften a
blow, adds planning across quarters.

## What
- **Sim:** a `capital` meter (0–10) in `world.toml`; earned from an
  election win, high approval quarters, and content effects. Spend 2–3 on
  a choice to halve its confidence loss or one faction hit (shown before
  you choose). Schema, validator, tests.
- **Bots:** a simple spending rule so balance stays meaningful.
- **GUI:** a capital pip bar in the top bar; a "use capital" toggle on
  each option.

## Files
`content/world.toml`, `crates/sim` (`game.rs`, `balance.rs`),
`crates/game` top bar and dilemma widget. Overlaps 0026 (cabinet) and 0027
(both add per-quarter resources): build one at a time.

## Done when
- Tests for earning and spending. Balance within bands.
- `scripts/check.sh` passes.
