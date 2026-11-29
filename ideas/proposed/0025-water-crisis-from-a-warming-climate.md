---
title: Add a water-crisis arc driven by a warming climate
kind: content
size: M
source: human
priority: P2
---

## Why
Paul's idea: a water crisis caused by global warming. The flood-season arc
(`varn_flood` → `flood_insurance` → `varn_dam`) is the "too much water" half
of a climate story; this adds the "too little" half, on the same river. The
existing `drought` dilemma (The Dry Summer, `society.toml`) is a one-off
with no follow-ups; this turns it into the start of a chain.

## What
2–3 new dilemmas in `content/dilemmas/environment.toml` (`arc:climate`),
fictional and set in Calder. Even-handed: climate action, farmers, city
households and growth each have defenders. For example:
- **The third dry year** (`min_turn` ~8): the Varn reservoirs fail again.
  Bans for households and industry in the capital / metering with steep
  prices for heavy users / emergency desalination (costly, energy-hungry) /
  buy water from Durmark upstream. Reads a new flag on `drought`'s options
  and `owe_durmark` / `durmark_channel`.
- **Who gets the water?**: farms, the Velorum factory and households share a
  fixed allocation. Someone's job or harvest is lost either way.
- **A climate plan** (later): a carbon levy and water-recycling law vs.
  adaptation only vs. a new reservoir. Reads the `varn_dam` outcome and
  `managed_retreat`.

Follow CLAUDE.md rule 6, with delayed effects such as crop failure, a
wildfire or migration to the capital, and no dangling flags.

## Files
`content/dilemmas/environment.toml` (below the flood arc), a flag addition
to `drought` in `content/dilemmas/society.toml`, and the regenerated
`docs/DECISION_TREE.md`.

## Done when
- The new dilemmas fire in greedy runs and add no dominant option.
- `drought` and a flood-arc flag have edges into the new arc.
- `scripts/check.sh` passes.
