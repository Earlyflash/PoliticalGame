---
title: Make a low Press meter matter mechanically
kind: mechanic
size: M
source: balance-report
priority: P3
depends_on: [0054]
---

## Why
Press falls from resignations, scandals and the left-lean bias, but nothing
reads it except a few requirements. Mean final Press for the greedy bot is
low with no consequence, so the bias experiment is toothless.

## What
Options (pick one, keep it data-driven): (a) scandal dilemmas gain
`requires = { max = { press = 35 } }` variants ("the press smells blood");
(b) a world-level rule: press below 30 adds -1 to a faction every N turns;
(c) press contributes a small weight to the election vote. Prefer (a) — content only.

## Done when
- A greedy run shows a measurable link between low Press and losing.
- `scripts/check.sh` passes; balance targets unchanged.
