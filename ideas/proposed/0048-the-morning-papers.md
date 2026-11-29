---
title: The morning papers each quarter
kind: ui
size: S
source: design-doc
priority: P1
---

## Why
The Press meter is a number, and its left-lean bias experiment is hard to
feel. A front page at the start of each quarter, from two fictional papers
with opposite slants, shows how your last decision was reported, and makes
a hostile press visible.

## What
- Two invented papers (one left-leaning, one right-leaning), each giving
  a headline on your last decision: friendly or harsh depending on Press,
  the option's `lean` and the paper's slant.
- Headlines from templates in `content/press.toml`, with optional
  per-option overrides (`headline_left`, `headline_right`).
- Shown as two small front pages on the report card or the start of
  the quarter; skippable.

## Files
New `content/press.toml`, schema + validator in `crates/sim`,
`crates/game` report widget. Distinct from 0020 (breaking news is an urgent
dilemma; this is a recap). Shares the newspaper art with 0020.

## Done when
- Screenshot showing both papers' headlines.
- `scripts/check.sh` passes.
