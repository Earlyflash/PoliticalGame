---
title: Breaking news that needs a quick decision
kind: mechanic
size: M
source: human
priority: P2
depends_on: [0051]
---

## Why
Every decision today waits patiently on the desk. Paul wants some events to
break suddenly and force a fast call, shown by a pixel-art newspaper flying
onto the screen. Time pressure adds a new feeling the game doesn't have.

## What
- **Schema (`crates/sim`):** an optional `urgent = { seconds = 20,
  default_option = 2 }` on a dilemma. The sim stays deterministic and has no
  clock: it just exposes the field, and the GUI calls `choose(default)` when
  time runs out. Add the validator check (the default option exists) and a
  test.
- **Content:** mark 2–3 existing or new dilemmas as urgent (e.g. the bombing
  plot, the bridge collapse). Use "events overtake you" outcomes for the
  default.
- **GUI:** a pixel-art newspaper spins in and lands with the headline,
  then the card shows a countdown bar. Respect a "no timers" accessibility
  setting (0018), which turns the timer off.
- `polsim` and the balance bots ignore the timer (they always choose).

## Files
`crates/sim` (content schema + validator), a few dilemma files,
`crates/game`. **Needs the GUI split (PR #8) merged first**, and pairs with
the pixel-art art style from the ministers work.

## Done when
- A screenshot shows the newspaper and countdown; a test covers the
  timeout default.
- `scripts/check.sh` passes; balance unchanged or within bands.
