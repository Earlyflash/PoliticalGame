---
title: Make citizen reactions bold and visual
kind: ui
size: S
source: playtest
priority: P1
depends_on: [0047]
---

## Why
The citizens' reaction text is small and easy to miss. Paul wants it bolder
and more striking.

## What
- Large quote cards with a pixel portrait, a name and job ("Mara, docker,
  Selm"), and a mood colour; the angriest one biggest.
- A short pop-in animation (respects reduce motion from 0034).

## Files
`crates/game` report widget. **Extends 0047** (voices from the street):
fold this into 0047 if it isn't built yet.
