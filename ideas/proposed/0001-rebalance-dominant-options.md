---
title: Make the five most "solved" dilemmas real dilemmas again
kind: balance
size: S
source: balance-report
---

## Why
`polsim balance` shows the greedy bot picks one option ~100% of the time in
16 dilemmas. Worst offenders: `drought` (opt 1), `same_sex_marriage` (opt 1),
`border_incident` (opt 1), `press_freedom` (opt 1), `central_bank` (opt 1).
A dilemma with an obvious answer breaks pillar 1 ("no free lunches").

## What
Retune effects on those five so the best option depends on the current state
(e.g. costs that hurt more when a meter is already low, or delayed blowback).
Keep the writing; adjust numbers, add delayed effects or flags.

## Done when
- None of the five appear in greedy `dominant_options`.
- `max_dominant_options` in balance.toml lowered to the new count (ratchet).
- `scripts/check.sh` passes.
