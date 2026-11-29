---
title: Reshuffle the cabinet and appoint replacements
kind: mechanic
size: M
source: design-doc
priority: P2
depends_on: [0026, 0058]
---

## Why
When a minister resigns their department just goes quiet, and three
resignations end the game. Choosing who replaces them, and being able to
reshuffle once a term, turns the cabinet into something you manage, not
only a countdown.

## What
- **Content:** 2 candidates per department in `world.toml`
  (`[[advisors.candidates]]`), each with a name, portrait seed, one-line
  bio and a bias (e.g. hawkish, cautious, union-friendly) that shifts which
  options they argue for or against.
- **Sim:** after a resignation, pick a replacement (starts at moderate
  confidence); a once-a-term reshuffle swaps any minister at a press cost
  and the sacked minister's resentment (a flag 0026 can read). Schema,
  validator, tests.
- **GUI:** an appointment card with the candidates' portraits (reuse
  the pixel-art portrait generator).

## Files
`content/world.toml`, `crates/sim` cabinet code, `crates/game`
(appointment card, portraits). **Overlaps 0026** (same cabinet code):
build 0026 first or together.

## Done when
- Tests: a replacement joins and its bias changes advice.
- Screenshot of the appointment card. `scripts/check.sh` passes.
