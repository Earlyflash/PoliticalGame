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
