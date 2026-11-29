---
title: Explore the decision tree you took
kind: ui
size: M
source: human
priority: P2
depends_on: [0017]
---

## Why
Paul's idea: at game end, a graphical map of your decisions that you can
pan and hover over. `docs/DECISION_TREE.md` already describes the whole
tree of flags; showing *your* path through it, and the branches you didn't
take, makes pillar 5 ("one decision tree") visible and invites a replay.

## What
- An interactive graph on the game-over screen (a tab next to the 0017
  recap): one node per dilemma you saw, in turn order, with an edge for
  each flag that linked one choice to a later dilemma, and for each
  delayed consequence ("because of …").
- Pan with drag, zoom with the wheel, hover a node to see the dilemma, your
  choice, its effects and what it caused. Branches you didn't take appear
  faded, with unseen dilemmas as "???".
- Build the graph from `GameState.history`, the log origins and the
  content's flag readers and setters. Put the graph-building in `crates/sim`
  (deterministic, with a test) and the drawing in `crates/game` (egui
  painter, or `egui_graphs`).

## Files
`crates/sim` (a `decision_graph()` helper + test), `crates/game`
game-over screen. **Extends 0017** (same screen; build 0017 first or
together). The codex in 0039 can reuse the faded "unseen" nodes.

## Done when
- Screenshot of the graph after a seeded autoplay game, with a hover
  tooltip.
- Test: the graph's nodes match the dilemmas in `history`.
- `scripts/check.sh` passes.
