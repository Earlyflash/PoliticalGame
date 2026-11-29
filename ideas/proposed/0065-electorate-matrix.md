---
title: A richer electorate: types by region and wealth
kind: mechanic
size: M
source: playtest
priority: P2
depends_on: [0055]
---

## Why
Five flat factions feel thin. Paul wants a matrix: traits (values) against
population types (e.g. workers, business owners, farmers, students,
retirees) in different places (north/south, cities/countryside) and at
different wealth levels. He's unsure "Military" belongs as a voter faction
unless it's needed for coups.

## What
- **Content:** population groups = type × region × wealth band, each with a
  share and a set of trait weights (security, fairness, tradition,
  prosperity, environment). Option effects hit traits; groups' approval
  follows their trait weights.
- **Military** becomes an institution meter (coup risk) rather than a voter
  bloc.
- Keep it data-driven and deterministic; bots and balance must still work.

## Files
`crates/sim` (factions model, schema, validator, tests, balance),
`content/world.toml`, many effects in dilemmas (a migration script maps
old faction effects to traits). **Large**: overlaps 0055 (election),
0015 (regions), 0059. Do a design doc first, then split it.
