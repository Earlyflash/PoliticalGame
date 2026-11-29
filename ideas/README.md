# Idea backlog

`proposed/` — ideas waiting to be implemented (oldest first).
`done/` — implemented ideas, each with an `## Outcome` section.

Humans may add ideas too: just drop a file in `proposed/`.

## Format

```markdown
---
title: Short imperative title
kind: content | balance | mechanic | ui
size: S | M          # anything bigger should be split
source: balance-report | design-doc | playtest | human
priority: P0 | P1 | P2 | P3   # P0 = do next; see docs/BACKLOG.md
depends_on: [0051]           # optional: ideas that must be done first
---

## Why
What problem this solves or what experience it adds (cite signals, e.g.
"greedy bot picks drought option 1 100% of the time").

## What
Concrete changes: dilemma ids, effects, flags, schema additions.

## Done when
Checkable acceptance criteria, e.g. "drought no longer in dominant_options",
"polsim validate has no new warnings", "check.sh passes".
```
