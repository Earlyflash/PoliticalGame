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

## Outcome
Content-only, all in `content/dilemmas/labour.toml`.

- **Compromise carries risk.** "Broker a phased compromise" keeps its upfront
  cost, but now has two chance-based delayed effects: wildcat walkouts by
  younger dockers who reject the deal (50%, economy/stability), and two
  operators moving freight to Durmark (40%, economy/treasury). The treasury
  "why" now names five years of retraining and wage top-ups.
- **New flag `selm_deal`**, set by both the compromise and "Meet the
  demands". A new `nurses_pay` callback reads it for players who compromised
  (the nurses cite the Selm no-sacking deal). `caved_selm` still gates
  `rail_strike`.
- **The other options are more viable.** The "Meet the demands" reroute risk
  drops from 70% to 50%. "Send the army" is a little softer up front
  (`stability -7, workers -12`, was -8/-14).
- **Inaction can create a martyr.** "Let it run its course" has a new 45%
  delayed effect: army trucks run insulin through the picket line and kill
  Emil Varga, setting `selm_martyr`. That makes `selm_memorial` reachable
  from two choices, and its "The order was mine" option still reads true.

Greedy, 3000 runs (before → after):

| | before | after |
|---|---|---|
| port_strike top-option share | 0.938 (compromise) | 0.837 (compromise); meet 0.107 |
| rail_strike fired | 15 | 244 |
| selm_memorial fired | 2 | 42 |
| port_strike_return fired | 2383 | 2120 |
| win rate | 45.7% | 42.1% |
| lost_election:term2 | 50.0% | 52.9% (max 55%) |
| dominant options | 6 | 4 |

`max_dominant_options` was tightened from 6 to 5 (populist still has 5).
A careful player now pays for Selm whichever way they go, so the greedy win
rate dropped about 3.6 points, and term-2 election losses moved closer to
their cap. Reducing the compromise's vote-faction hits kept the drop small.
