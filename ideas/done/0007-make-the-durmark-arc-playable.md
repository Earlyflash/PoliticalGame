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

## Outcome
Content-only, all in `content/dilemmas/security.toml`. Greedy, 3000 runs, seed 1:

| | before | after |
|---|---|---|
| border_incident picks (0/1/2/3) | 94 / 0 / 3 / 3 % | 60 / 13 / 9 / 18 % |
| durmark_ultimatum fired | 1 | 225 |
| kessel_villages fired | 0 (never_fired) | 13 |
| durmark_provocation fired / top pick | 50 / 98 % | 925 / 93 % |
| durmark_gas fired / top pick | 34 / 97 % | 418 / 66 % |
| dominant options | 6 | 4 |
| win rate | 45.7 % | 42.0 % |

- **border_incident**: "Demand an apology" costs more military (-4) and less
  rural (+1). It has a second minister against it, plus a 50% delayed backlash
  (the "invoice for a dead soldier" rally) that also sets `durmark_appeased`.
  So taking the money can lead to the border posts moving too. Mobilising is
  cheaper (+3 rural, smaller costs), and finance no longer argues against it.
- **durmark_ultimatum**: most of the cost of "Hold the line" now arrives as a
  60% delayed trade collapse. Labour argues against it instead of finance,
  whose confidence is usually near resignation by then and made the option
  unpickable. "Stand down" has a 50% delayed officers' open letter.
- **durmark_provocation**: force gets a 50% delayed sniper incident, the court
  gets a 50% delayed interim order, and there is a new third option to
  compensate the farmers and fence the line.
- **bombing_plot**: the judicial-warrants option is slightly cheaper. Without
  this it crossed the 97% dominance line once the arc changes shifted the
  greedy bot's game states.
- `max_dominant_options` RATCHET 6 → 4.

Left over: `imf_loan` sits right at the 97% line (dominant on main at seeds 2
and 3, and here at seed 1). `selm_memorial` dropped from 2 greedy fires to 0,
but random and populist still reach it. Both are candidates for a follow-up
idea.
