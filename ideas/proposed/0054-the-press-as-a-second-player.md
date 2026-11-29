---
title: The press as a second player
kind: mechanic
size: M
source: human
priority: P1
depends_on: [0048, 0026]
---

## Why
Paul likes the press acting with its own goals: breaking stories you hoped
to bury, and being courted, leaked to or fought. It must be a
**deterministic, seeded, rule-based AI** with no LLM or token use at
runtime, so it stays testable and free to run. Today the press is a meter
plus a left-lean bias.

## What
- **Sim:** a `Press` actor with a few papers (from 0048), each with a slant,
  an appetite for scandal and a relationship score with you. Each quarter
  it scores open "stories" (flags marked `story = true`, delayed
  consequences, minister leaks from 0026) by juiciness and slant, and may
  run one, which fires a press dilemma or effect. All picks use
  `sim::rng::Rng`.
- **Player moves:** an occasional action between dilemmas: grant an
  interview (court), leak a rival's story (trade), or attack a paper
  (raises its hostility, rallies your base). Each has costs.
- **Content:** `story` tags on existing scandal flags; 2–3 press dilemmas
  for when a story breaks.
- Replaces `press_bias_left` with a slant per paper; keep the old switch
  until balance is re-checked.

## Files
`crates/sim` (new `press.rs`, schema, validator, tests, balance bots),
`content/world.toml`, a few dilemma files (`story` tags), `crates/game`
(press actions). Builds on 0048 (papers) and 0026 (leaks); clashes with
0005 (press should bite), so fold 0005 into this one.

## Done when
- Tests: the same seed runs the same stories; courting changes which
  stories run.
- Balance within bands. `scripts/check.sh` passes.
