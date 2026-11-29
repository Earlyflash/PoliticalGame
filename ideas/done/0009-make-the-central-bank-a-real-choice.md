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
Content-only change to the `central_bank` block in
`content/dilemmas/economy.toml`, re-tuned after #7, #10, #14, #15, #16 and #17
merged (main's greedy term-2 loss rate already sat at 0.53 against a 0.55 cap).

- **Lean in private** now spares voters up front (`workers +4`, `rural +1`)
  at a bigger standing cost (`-4`, was -3). The delayed risk (`chance` 0.75 → 0.6)
  now lands on the economy and Calder's credibility abroad
  (`economy -4, standing -3`) rather than on wages.
- **Respect independence** is unchanged. An earlier draft added costs to it
  (a rural hit, an uncertain recovery), but any extra voter cost there pushed
  greedy term-2 losses past the 0.55 cap, so the choice was opened up from
  the lean side instead.
- `leaned_on_bank` and its two readers in `budget_review` are unchanged.

`polsim balance --json --runs 3000` (seed 1), central_bank pick share
(respect / lean / attack):

| policy | before | after |
|---|---|---|
| greedy | 0.977 / 0.021 / 0.002 | 0.784 / 0.215 / 0.001 |
| populist | 0.961 / 0.016 / 0.023 | 0.532 / 0.461 / 0.007 |

`central_bank` has left the dominant lists. Greedy now has 0 dominant
options and populist has 1 (`durmark_gas`), so the `max_dominant_options`
RATCHET tightens 2 → 1. Greedy term-2 losses are 0.541 on seed 1 (main 0.532),
and 0.549 on seeds 2 and 3 (main 0.546). The cap is tight on main as well, so
it is worth an idea of its own.
