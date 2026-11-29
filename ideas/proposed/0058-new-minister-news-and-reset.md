---
title: New minister appointed: news graphic and a fresh relationship
kind: mechanic
size: S
source: playtest
priority: P1
---

## Why
When a minister is sacked or resigns, the replacement should be a moment,
and the new minister shouldn't inherit the old one's grudge.

## What
- A "New Minister for …" news graphic with the new portrait and a one-line
  bio.
- **Sim:** the new minister starts at a fresh confidence (e.g. the start
  value) for that ministry; other consequences (flags, meters, scheduled
  effects) carry on. Test.

## Files
`crates/sim` cabinet code (+ test), `crates/game`. **Overlaps 0044**
(reshuffle and candidates) and 0026: build with 0044.
