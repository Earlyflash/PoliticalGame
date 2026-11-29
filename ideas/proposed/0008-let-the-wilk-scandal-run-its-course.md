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
