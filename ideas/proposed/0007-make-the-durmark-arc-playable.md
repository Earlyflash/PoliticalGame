---
title: Make the Durmark border arc actually play out
kind: balance
size: M
source: balance-report
---

## Why
`border_incident` (Shots at Kessel Pass) fires in ~90% of greedy games, but
the greedy bot picks option 0 ("Demand an apology") 94% of the time. Only
the other options set `mobilised` / `durmark_appeased` / `durmark_channel`,
so the whole Durmark arc behind it is nearly dead content
(greedy, 3000 runs, seed default):

| dilemma | fired | note |
|---|---|---|
| durmark_ultimatum | 1 | needs `mobilised` |
| kessel_villages | 0 | in `never_fired` (needs `durmark_standoff`) |
| durmark_provocation | 50 | option 0 picked 98% (dominant) |
| durmark_gas | 34 | option 1 picked 97% (dominant) |

Two of the six greedy `dominant_options` are in this arc.

## What
- `border_incident` option 0 is the cheap, safe answer: it pays
  `treasury +2` with almost no cost. Give it a real cost (e.g. a `delayed`
  effect with `chance` ~0.5: Durmark's president uses the "invoice for a dead
  soldier" at his rallies; a second patrol incident; `military` down further),
  and/or make options 2–3 slightly more attractive, so that the bot spreads
  its picks and the arc flags actually get set.
- Rebalance `durmark_provocation` and `durmark_gas` so neither has a
  dominant option. Add a minister arguing against the currently dominant
  option where one is missing.
- Check the chain `mobilised → durmark_ultimatum → durmark_standoff →
  kessel_villages` is reachable in practice, not just in theory.
- Keep it content-only.

## Files
`content/dilemmas/security.toml` (border_incident, durmark_ultimatum,
kessel_villages, durmark_provocation), the `durmark_gas` block at the end of
`content/dilemmas/foreign.toml`, plus the regenerated `docs/DECISION_TREE.md`
and possibly the `max_dominant_options` ratchet in `balance.toml`.

## Done when
- `kessel_villages` is no longer in greedy `never_fired`; durmark_ultimatum
  and durmark_provocation fire in > 100 of 3000 greedy runs.
- `durmark_gas` and `durmark_provocation` are not in `dominant_options`, and
  no new dominant option appears.
- `scripts/check.sh` passes; if the dominant count dropped, lower the
  `max_dominant_options` RATCHET to the new value.
