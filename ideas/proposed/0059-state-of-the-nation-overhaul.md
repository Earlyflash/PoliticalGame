---
title: Visual overhaul of State of the Nation
kind: ui
size: S
source: playtest
priority: P2
---

## Why
The State of the Nation panel is a column of bars. Paul suggests pie charts
and a general visual overhaul.

## What
- Faction weights as a pie or donut (who your voters are), approval as
  coloured slices or rings, stats as gauges.
- Keep it readable at Steam Deck size, and colourblind-safe (0035).

## Files
`crates/game` meters widget. **Overlaps 0016** (trends), 0034 (animated
meters), 0022 (hidden stats) and 0064 (faction matrix): agree one design
before building.
