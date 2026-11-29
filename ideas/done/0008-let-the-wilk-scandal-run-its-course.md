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
  Minister Amara Vos 45 confidence: she commissioned the inquiry and tells
  you to find another minister to defend the black bars. Unless she trusts
  you a lot, she resigns. Redacting also costs `stability -2` straight away.
  The leak is likelier (0.65 → 0.85), a little harsher, and sets a new flag,
  `inquiry_leaked`. Every option now costs a minister: Wilk, Vos or Fenn.
  A smaller Vos hit (-15 to -35) was tried first: the greedy bot still
  redacted, Vos was left fragile and resigned later, and greedy's
  second-election losses went past `max_single_cause`.
- **inquiry_leaked** is read by `press_freedom`: a briefing callback, and an
  option callback that makes the licence review cost an extra
  `press -4, progressives -3` ("nobody believes it's about compliance").
- **wilk_memoir**, now that it fires, was a new dominant option (endorse Wilk
  ~100%). Endorsing now risks a delayed leak of the original chapter
  (`chance 0.6`), and "Let him publish" gains `progressives +3`.
- The tell-all is still only reachable via `wilk_sacked`: a delayed effect
  can't change a minister's confidence, so the leak can't push Wilk out
  without a schema change. Not done here.

`polsim balance --json --runs 3000` (seed 1), main at 0a44fa2 vs this change:

| | greedy before | greedy after | populist before | populist after |
|---|---|---|---|---|
| win rate | 0.420 | 0.406 | 0.426 | 0.480 |
| lost second election | 52.1% | 53.6% | 50.9% | 43.0% |
| dominant options | 4 | 1 | 3 | 1 |
| inquiry_report picks (full / redact / Fenn) | 0 / 100 / 0% | 48 / 30 / 22% | 0 / 100 / 0% | 38 / 9 / 53% |
| wilk_memoir fired | 0 | 713 | 0 | 631 |

`max_dominant_options` ratcheted 4 → 2 (the long-term target).
