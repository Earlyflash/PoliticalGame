---
title: Starting scenarios and difficulty
kind: mechanic
size: S
source: design-doc
priority: P2
---

## Why
Every game starts from the same Calder: the same meter values, the same
cabinet, the same weights. Replays feel the same at the start, and there's
no easier way in for new players or harder challenge for experienced ones.

## What
- **Content:** `content/scenarios/*.toml`, each overriding starting values,
  per-turn drift and a few flags, with a short intro text. For example:
  "A fresh mandate" (the current default), "After the crash" (low treasury,
  angry workers), "A fragile coalition" (lower win threshold, a disloyal
  minister), "Easy" (gentler fail lines).
- **Sim:** load a scenario on top of `world.toml`; the balance tool runs
  each scenario (`--scenario`). Schema, validator, test.
- **GUI:** a scenario picker on the title screen.

## Files
New `content/scenarios/`, `crates/sim/src/content.rs` (+ validator),
`crates/polsim` (`--scenario`), the title screen in `crates/game`. Light
overlap with 0022 and 0023 if they also add `world.toml` fields.

## Done when
- Each scenario validates; the default scenario gives the same balance
  numbers as today.
- `scripts/check.sh` passes; `balance.toml` bands apply to the default.
