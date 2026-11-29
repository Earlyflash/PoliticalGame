---
title: Add cyber-attack and other topical dilemmas
kind: content
size: M
source: human
priority: P2
---

## Why
Paul asked for dilemmas about hacking of government and other issues
people see in the news. The deck has no technology, data or
disinformation issues at all.

## What
A new `content/dilemmas/digital.toml` (`arc:digital`) with 3–4 dilemmas,
all set in Calder with invented people, firms and groups (CLAUDE.md rule 5:
real *issues*, no real events, companies or names). For example:
- **The ransom note:** hackers have locked the national health records and
  want payment. Pay quietly / refuse and rebuild for weeks / let the
  security services hack back and risk escalation. Sets `paid_ransom`,
  `hacked_back`.
- **Who did it?** Intelligence points at Durmark but can't prove it. Accuse
  publicly / keep it quiet / retaliate in secret. Reads `durmark_*` flags.
- **The deepfake:** a fake video of a minister spreads before a by-election.
  Force platforms to take it down (free-speech cost) / rebut it and let it
  run / a new disinformation law.
- **Data for safety:** a contract with a big data firm to predict benefit
  fraud and crime, which is cheap and effective but opaque.

Follow rule 6: varied option counts, a minister against every option,
honest leans, delayed effects with a `chance`, and no dangling flags.

## Files
New `content/dilemmas/digital.toml` only, plus the regenerated
`docs/DECISION_TREE.md`. Overlaps with 0024 in spirit, not in files.

## Done when
- All new dilemmas fire in greedy runs with no dominant option.
- `scripts/check.sh` passes.
