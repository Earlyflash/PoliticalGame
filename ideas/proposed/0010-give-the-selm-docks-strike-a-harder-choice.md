---
title: Give the Selm docks strike a harder choice
kind: balance
size: S
source: balance-report
---

## Why
`port_strike` (The Docks Fall Silent) is the root of the Selm arc and fires
in ~92% of greedy games, but the greedy bot picks option 1 ("Broker a phased
compromise") 93.8% of the time. The compromise costs only
`treasury -3, business -2` for `workers +3`. The arc flags come from the
other options (`caved_selm`, `army_selm`, `selm_martyr`), so their
follow-ups are nearly dead for a careful player:

| dilemma | greedy fired / 3000 | needs |
|---|---|---|
| rail_strike | 15 | `caved_selm` |
| selm_memorial | 2 | `selm_martyr` |
| nurses_pay callbacks | rarely shown | `caved_selm` |

The middle option is free, so the arc's best writing is almost never seen.

## What
- Give the compromise a real cost or risk: e.g. a `delayed` effect with a
  `chance` where the phasing collapses, the operators move freight to a
  foreign port, or the union splits and wildcat strikes follow.
- Optionally let the compromise set a flag that `rail_strike` or
  `nurses_pay` reads (other unions want "a Selm deal" too), so a careful
  player still meets the follow-ups.
- Don't make "Send the army" or "Meet the demands" dominant instead.
- Content-only.

## Files
`content/dilemmas/labour.toml` (port_strike, maybe rail_strike and
nurses_pay callbacks), the regenerated `docs/DECISION_TREE.md`.

## Done when
- greedy top-option share on `port_strike` < 0.85.
- `rail_strike` fires in > 150 and `selm_memorial` in > 30 of 3000 greedy
  runs.
- `scripts/check.sh` passes.
