---
title: Prototype a real-time cabinet room
kind: ui
size: S
source: human
priority: P1
depends_on: [0045]
---

## Why
Paul likes the idea of ministers arguing live in speech bubbles,
interrupting each other, while you cut in, back someone or walk out, but
isn't sure how it would work. Build a **small throwaway prototype** first
to find out if it's fun, before any real design.

## What
- One hard-coded dilemma (e.g. the port strike) played as a scene: three
  ministers' bubbles appear on a timer, each a line of argument; a new
  line can interrupt the last.
- The player can: back a minister (their next line gets stronger), cut
  someone off, ask "what are the numbers?" (a briefing, per
  `docs/DESIGN_PILLAR.md`), or call the decision at any time.
- Pacing is scripted and seeded; no AI or LLM at runtime.
- Behind a `--cabinet-room` flag; doesn't touch the normal game loop or
  `crates/sim`.
- Write a half-page playtest note in `docs/PROTOTYPES.md` (D: "The
  Cabinet Room"): what worked, what didn't, keep or drop.

## Files
`crates/game` only (new `screens/cabinet_room.rs`, a flag), reusing the
portraits and speech bubbles. Small enough to run alongside other work.

## Done when
- The scene plays end to end; a short recording or screenshots.
- The playtest note says keep, change or drop.
- `scripts/check.sh` passes.
