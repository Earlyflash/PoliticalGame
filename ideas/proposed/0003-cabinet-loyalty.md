---
title: "Prototype B groundwork: advisor loyalty and recommendations"
kind: mechanic
size: M
source: design-doc
---

## Why
docs/PROTOTYPES.md — Prototype B ("The Cabinet") needs ministers with
loyalty who recommend options, so choices feel personal.

## What
- Schema: `options[].advocate = "<advisor id>"` (optional); advisors get a
  `loyalty` meter (start 60) tracked in game state.
- Choosing an advocated option: +6 loyalty for the advocate, -3 for other
  advocates on the same card. Loyalty <= 15 → the advisor resigns (log entry,
  flag `resigned_<id>`), removing their dilemmas' advisor line.
- GUI: show "Recommended by <name>" under the option.
- Validator: unknown advocate = error. Tests for loyalty + resignation.
- Tag 6 existing dilemmas with advocates.

## Done when
- Unit tests cover loyalty change and resignation; check.sh passes;
  screenshot shows recommendations on the card.
