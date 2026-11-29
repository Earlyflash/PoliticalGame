---
title: Let the Wilk scandal run its course
kind: balance
size: S
source: balance-report
---

## Why
`inquiry_report` (The Inquiry Reports) fires in ~2000 greedy games and the
greedy bot picks option 1 ("Publish a redacted version") 100% of the time,
and so do the populist bots. It's one of the six `dominant_options`.
Option 0 is the only path that sets `wilk_sacked` from this dilemma, so the
payoff `wilk_memoir` (The Tell-All) is in the greedy and populist
`never_fired` lists. A scandal you can always bury isn't a dilemma.

The redacted option's only real cost is a delayed leak (`chance = 0.65`,
3 turns later). The bot seems to price that in and still prefer it, because
publishing in full costs `stability -4, rural -5` and fires the agriculture
minister.

## What
- Make the redacted option hurt more: either a larger or likelier leak, or
  an immediate cost (e.g. `confidence` hit to the justice minister, who
  argues against it), so that full publication or sacrificing Fenn wins
  sometimes.
- Consider giving the redaction leak path a way into `wilk_memoir` too
  (e.g. the leak sets a flag and `wilk_memoir` reads it), so the tell-all
  can also happen to a government that tried to hide things. Read
  `minister_scandal` first; it can also set `wilk_sacked`.
- Content-only.

## Files
`content/dilemmas/society.toml` (inquiry_report, wilk_memoir; maybe
minister_scandal), the regenerated `docs/DECISION_TREE.md`, possibly the
`balance.toml` ratchet.

## Done when
- `inquiry_report` is not in greedy or populist `dominant_options`.
- `wilk_memoir` fires in > 100 of 3000 greedy runs.
- No dangling-flag warnings; `scripts/check.sh` passes.

## Outcome
Content-only, in `content/dilemmas/society.toml`.

- **inquiry_report, "Publish a redacted version"** now costs Justice
  Minister Amara Vos 35 confidence (she commissioned the inquiry and refuses
  to defend the black bars), plus an immediate `stability -2`. The leak is
  likelier (0.65 → 0.85), a little harsher, and sets a new flag,
  `inquiry_leaked`. Every option now risks a minister: Wilk, Vos or Fenn.
- **inquiry_leaked** is read by `press_freedom`: a briefing callback, and an
  option callback that makes the licence review cost an extra
  `press -4, progressives -3` ("nobody believes it's about compliance").
- **wilk_memoir**, now that it fires, was a new dominant option (endorse Wilk
  ~100%). Endorsing now risks a delayed leak of the original chapter
  (`chance 0.6`), and "Let him publish" gains `progressives +3`.
- The tell-all is still only reachable via `wilk_sacked`: a delayed effect
  can't change a minister's confidence, so the leak can't push Wilk out
  without a schema change. Not done here.

`polsim balance --json --runs 3000` (seed 1):

| | greedy before | greedy after | populist before | populist after |
|---|---|---|---|---|
| win rate | 0.457 | 0.395 | 0.425 | 0.407 |
| dominant options | 6 | 1 | 5 | 3 |
| inquiry_report picks (full/redact/Fenn) | 0/100/0% | 12/81/7% | 0/100/0% | 22/49/29% |
| wilk_memoir fired | 0 | 197 | 0 | 397 |

`max_dominant_options` ratcheted 6 → 4.
