---
title: Add dilemmas with no morally clear answer
kind: content
size: M
source: human
---

## Why
Paul wants choices where the "best" option is unclear on moral grounds, not
only on the numbers. Many current dilemmas are hard because of trade-offs
between factions; fewer make the player doubt what's right (pillar 2:
"the player should hesitate").

## What
3–4 new dilemmas in a new `content/dilemmas/conscience.toml`
(`arc:conscience`), each pitting two real goods against each other, with
named, human stakes. For example:
- **The hostage:** pay a ransom for a kidnapped aid worker, which funds the
  next kidnapping, or refuse and let her family watch.
- **The organ list:** a rich donor offers to fund a transplant unit if his
  daughter goes first on the waiting list.
- **The informant:** a gang leader who has saved lives as an informant is
  about to be charged for a murder he committed years ago.
- **The ration:** one dose of a scarce new drug, and a child and a
  frontline doctor both need it.

Keep the effects modest and balanced so the numbers don't settle it; the
weight should be in the `text`, `outcome` and ministers' advice. Follow
rule 6 and add delayed effects where a choice could come back.

## Files
New `content/dilemmas/conscience.toml` only, plus the regenerated
`docs/DECISION_TREE.md`. No file overlap with 0019.

## Done when
- No new dominant options; for each new dilemma the greedy bot's top
  option share is < 0.7.
- `scripts/check.sh` passes.
