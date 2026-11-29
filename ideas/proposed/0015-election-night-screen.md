---
title: Make election night a moment
kind: ui
size: M
source: playtest, human
priority: P1
depends_on: [0055]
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

### Swingometer and results map (Paul's idea)
Election night only, and meant to be graphical and fun:
- **Swingometer:** a big pixel-art pointer that swings from the last
  result (or 50% for the first election) to tonight's vote share, with
  the `win_threshold` marked. It wobbles as results come in and settles on
  the final share.
- **Results map:** a pixel-art map of Calder whose regions colour in one at
  a time as they "declare", in your colour or the opposition's, with a
  running tally. Ends on the final result card above.
- **Regions don't exist yet.** Add them in content: `[[regions]]` in
  `world.toml` (e.g. the capital, Selm and the coast, the Varn valley, the
  north, the Kessel border), each with a weight and a faction mix (the
  capital is mostly progressives and business, the Varn valley mostly
  rural). A region's result is the weighted approval of its factions, so
  the national result is unchanged. Schema field, validator check (weights
  and mixes add up), and a test that the regions add up to the national
  vote, in `crates/sim`.
- Map art: one image with a mask colour per region, or simple pixel
  polygons drawn in code; in the same style as the ministers' portraits.
- Skippable with a key or click; `--screenshot` captures the final state.

## Files
`crates/game` (new election card, swingometer, map), maybe `ElectionResult`
in `crates/sim/src/game.rs`, `[[regions]]` in `content/world.toml` with its
schema in `crates/sim/src/content.rs`, and map art under `crates/game/assets/`. Run after 0013.

## Done when
- Screenshots of the swingometer, the map part-way through and the final
  card.
- A test shows the regions add up to the national vote.
- A screenshot of an election card is attached (use `--autoplay` far enough
  to reach turn 12).
- `scripts/check.sh` passes; the balance numbers are unchanged.
