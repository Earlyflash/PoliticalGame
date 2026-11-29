---
title: Top bar: a clear re-election chance gauge
kind: ui
size: S
source: playtest
priority: P1
depends_on: [0055]
---

## Why
The top bar's number isn't clearly the re-election chance. Paul wants it
labelled clearly, ideally as a small swingometer.

## What
- Label it "Re-election chance" and show it as a mini swingometer with the
  winning line marked, using the new result model from 0055 (seats or
  coalition chance, not raw approval).
- Hover explains what's driving it.

## Files
`crates/game` top bar. **Depends on 0055**; shares the swingometer art with
0015.
