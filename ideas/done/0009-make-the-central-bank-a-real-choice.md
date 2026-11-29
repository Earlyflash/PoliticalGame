---
title: Make the central bank standoff a real choice
kind: balance
size: S
source: balance-report
---

## Why
`central_bank` fires in ~2500 of 3000 greedy games and the greedy bot picks
option 0 ("Respect the bank's independence") 99.3% of the time (populist:
98.3%). It is dominant for both policies. Option 0 has a short-term hit
(`economy -6, workers -3`) but a reliable delayed recovery
(`economy +7, workers +3`), while "Lean on the governor" has a 0.75 chance
of inflation getting worse, and "Attack the bank publicly" is heavily
punished. Doing the textbook thing is simply right, which breaks pillar 1.

## What
- Make independence cost someone real: a mortgage-holder squeeze that
  lands on `workers` / `rural` before the recovery, a lower `chance` on the
  recovery, or a `progressives`/`workers` faction hit that matters before an
  election.
- Make "lean in private" a gamble worth taking sometimes (e.g. lower the
  bad-outcome chance, or a small immediate upside for voters) without
  making it the new dominant answer.
- Keep the `leaned_on_bank` flag and its two readers in `budget_review`
  working.
- Content-only.

## Files
`content/dilemmas/economy.toml` (central_bank block only), the regenerated
`docs/DECISION_TREE.md`, possibly the `balance.toml` ratchet.

## Done when
- `central_bank` is not in greedy or populist `dominant_options`, and the
  top option share for greedy is < 0.85.
- `scripts/check.sh` passes.

## Outcome
Content-only change to the `central_bank` block in `content/dilemmas/economy.toml`.

- **Respect independence** now also costs `rural -1` (farm overdrafts
  reprice), gives a smaller `standing +3` (was +4), and the recovery is no
  longer certain (`chance = 0.8`).
- **Lean in private** spares mortgage holders (`workers +2`), costs less
  standing (`-2`, was -3), and the inflation spiral is a coin flip
  (`chance = 0.5`, `economy -4, workers -4`; was 0.75, -5/-5).
- `leaned_on_bank` and its two readers in `budget_review` are unchanged.

`polsim balance --json --runs 3000`, central_bank pick share:

| policy | before | after |
|---|---|---|
| greedy | 0.993 / 0.006 / 0.000 | 0.754 / 0.246 / 0.000 |
| populist | 0.983 / 0.006 / 0.011 | 0.696 / 0.301 / 0.003 |

`central_bank` has left both dominant lists. Greedy dominant options went
from 6 to 5, so the `max_dominant_options` RATCHET tightens 6 → 5.
Side effects: greedy win rate 0.457 → 0.401 and populist 0.425 → 0.356,
because the textbook answer is no longer free (populist moves toward its
0.65 ratchet target). `imf_loan` option 0 sits right on the 0.97 threshold
(0.965 → 0.970) and now counts as dominant for greedy; worth its own idea.
