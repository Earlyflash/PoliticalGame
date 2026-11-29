---
title: Connect standalone dilemmas to the decision tree
kind: content
size: S
source: design-doc
priority: P2
---

## Why
docs/DECISION_TREE.md shows several dilemmas with no incoming or outgoing
flag edges (e.g. `same_sex_marriage`, `housing_crisis`, `pension_age` reads
only one flag). Pillar 5: every decision should echo somewhere.

## What
For 3 standalone dilemmas: make at least one option set a flag, and add a
callback (briefing text or option callback) in a *different* arc that reads
it. Prefer non-obvious links (e.g. rent controls → nurses can't afford the
capital → nurses_pay briefing).

## Done when
- The 3 dilemmas have edges in the regenerated DECISION_TREE.md.
- No dangling-flag warnings. `scripts/check.sh` passes.
