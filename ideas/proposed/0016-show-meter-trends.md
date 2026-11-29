---
title: Show where each meter is heading
kind: ui
size: S
source: playtest
priority: P2
---

## Why
The left panel shows each meter's current value and fail line, but not its
direction. Playing `polsim play --seed 7`, the useful questions are "is
Treasury sliding?" and "did Rural recover since the bloc vote?", and the
only way to answer them is scrolling the log. Treasury also drains by
`per_turn = -1`, which the player can't see happening. Trends turn the
numbers into a story at a glance, and make delayed consequences visible when
they land.

## What
- `sim`: record a per-turn snapshot of every meter in `GameState` (a
  `Vec<BTreeMap<String, i32>>`, or one compact `Vec<i32>` per meter),
  appended in `advance()`. Deterministic, and serialisable for saves.
- `game`: next to each meter bar, a small sparkline of the last ~8 quarters
  and a ▲/▼ with the change since last quarter; the tooltip lists what moved
  it this quarter (from the report's consequences).

## Files
`crates/sim/src/game.rs` (state + advance), the meters panel in
`crates/game`. Run after 0013. Conflicts lightly with 0014 (both add to
`GameState`); merge one, rebase the other.

## Done when
- Screenshot shows sparklines and arrows on all meters.
- A sim test checks the history length equals the turns played.
- `scripts/check.sh` passes; the balance numbers are unchanged.
