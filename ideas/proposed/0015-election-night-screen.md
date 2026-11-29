---
title: Make election night a moment
kind: ui
size: S
source: playtest
---

## Why
Elections are the game's main win/lose check (`lost_election:term2` is 50% of
greedy endings), but the result shows up as one line in the turn report.
Pillar 6 is coalition arithmetic, and the player never sees the arithmetic:
which factions carried them, which deserted, how far they were from the
threshold. A loss should read as "the rural vote collapsed after the trade
bloc", not as a bare percentage.

## What
- When `TurnReport.election` is set, show a dedicated card before the
  normal report: the vote share against `win_threshold`, a bar per faction
  (approval × weight = contribution), and the change since the last election
  or since the start of the game.
- Name the two biggest faction swings and, if possible, the past decisions
  that moved them most (the `history` and log already record origins).
- If `ElectionResult` lacks the per-faction breakdown, add it in `sim`
  (a deterministic snapshot of the faction values at the election) with a
  test.

## Files
`crates/game` (new election card), maybe `ElectionResult` in
`crates/sim/src/game.rs`. Run after 0013.

## Done when
- A screenshot of an election card is attached (use `--autoplay` far enough
  to reach turn 12).
- `scripts/check.sh` passes; the balance numbers are unchanged.
