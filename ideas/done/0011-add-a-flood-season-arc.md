---
title: Add a flood-season arc in its own file
kind: content
size: M
source: design-doc
---

## Why
There are 39 dilemmas across 7 arcs, and `health.toml` has only 3. A typical
two-term game draws ~23 dilemmas, so a player sees most of the deck in one
run. The game needs more breadth, and climate and infrastructure issues are
missing entirely. A new arc in a **new file** adds content without touching
any other idea's files.

## What
A 3-dilemma chain in a new `content/dilemmas/environment.toml`
(`arc:flood`), for example:
1. **The river at Varn** (root, `min_turn` ~4): the Varn rises after a wet
   spring. Options: open the floodgates onto farmland to spare a town /
   evacuate the town and protect the farms / reinforce the levees and hope
   / ask Durmark to release water upstream. Sets flags such as
   `flooded_farms`, `flooded_town`.
2. **Who pays?**: insurers refuse flood claims; a state reinsurance
   scheme vs. letting the market price risk vs. a managed retreat from the
   floodplain. Reads the root's flags with `requires` / `callbacks`.
3. **The dam**: a big hydro and flood-defence dam that would drown an old
   village. Reads earlier flags, has delayed consequences.

Follow CLAUDE.md rule 6: 2–4 sentences each, varied option counts, every
option with a `why`, an `outcome`, a minister arguing against it, an honest
`lean`, and at least one `delayed` effect with a `chance`. Read existing
flags with callbacks where it fits (e.g. `cut_services` → the levee
maintenance was "deferred", or `durmark_channel` → Durmark picks up the
phone). Every new flag must be read by something in the new file.

## Files
New file `content/dilemmas/environment.toml` only, plus the regenerated
`docs/DECISION_TREE.md`. No edits to existing dilemma files (callbacks read
existing flags; they don't change their setters).

## Done when
- 3 new dilemmas validate with 0 warnings and all fire in greedy runs.
- None of them add a dominant option.
- `scripts/check.sh` passes, with greedy win rate and mean turns inside the
  `balance.toml` bands.

## Outcome
Added `content/dilemmas/environment.toml` (`arc:flood`) with three dilemmas:
- **The River at Varn** (`varn_flood`, root, `min_turn = 4`, 4 options): flood
  the farms, evacuate Harl, raise the levees with the army, or ask Durmark to
  hold back its reservoirs. Reads `cut_services` (deferred levee maintenance)
  and `durmark_channel` / `durmark_standoff` (whether Durmark helps). Sets
  `varn_flood`, `flooded_farms`, `flooded_town`, `owe_durmark`, and queues
  the followup.
- **Who Pays?** (`flood_insurance`, followup 3 turns later, 3 options): state
  reinsurance, market pricing, or a paid managed retreat. Reads
  `flooded_farms` / `flooded_town`. Sets `state_flood_cover`, `flood_priced`,
  `managed_retreat`.
- **The Dam at Oskel** (`varn_dam`, `min_turn = 10`, 2 options): build the dam
  and drown a village, or restore the wetlands. Reads `managed_retreat`,
  `flood_priced`, `state_flood_cover` and `owe_durmark`.

All three fire in greedy runs (1606 / 1405 / 1138 of 2000 games) with no
option above 68%, so none adds a dominant option. Measured against main at
02a34a5 (after #17): greedy win rate 40.6% -> 43.7%, second-election losses
53.4% -> 51.1%; populist 48.5% -> 46.9%. An earlier draft against an older
main cut greedy wins to 32.5% and pushed second-election losses past the 55%
cap, so the arc's costs were softened until the check passed.
