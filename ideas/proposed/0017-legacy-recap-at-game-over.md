---
title: End the game with a legacy recap
kind: ui
size: S
source: design-doc
priority: P2
---

## Why
Pillar 4 says consequences echo and are explained, but the game-over card is
one heading and a paragraph. The player never sees the shape of their
presidency: the decisions that defined it, the chains of "because of …",
where they landed politically. A good recap is what makes people want to
play again and do it differently, and it doubles as a shareable screen for
Steam.

## What
On the game-over card, below the ending text:
- **Defining decisions:** the 3–5 choices with the largest total effect
  (immediate + delayed), each with its dilemma title, the chosen label and
  the consequences that traced back to it (`Origin` / log entries).
- **Your politics:** the `lean_label`, plus a line on how the press bias
  treated you, if it fired.
- **Cabinet:** who resigned and over which dilemma.
- **Roads not taken:** a count of the dilemmas or arcs never seen this run
  ("You never met Durmark's tanks"), as a nudge to replay.
- Compute it from data already in `GameState`; add a helper in `sim` only if
  the rollup is non-trivial, with a test.

## Files
The game-over card in `crates/game`; maybe a `recap()` helper in
`crates/sim`. Run after 0013.

## Done when
- Screenshot of a recap for a win and a loss (seeded autoplay).
- `scripts/check.sh` passes; the balance numbers are unchanged.
