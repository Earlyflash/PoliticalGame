---
title: Make the chronicle toggleable
kind: ui
size: S
source: playtest
priority: P1
---

## Why
The chronicle (right-hand log) is useful while developing but not needed in
the real game, and it takes a lot of width.

## What
- A toggle (options screen 0032, and a small button on the panel); default
  off for release builds, on for dev builds.
- When off, the freed width goes to the meeting room / dilemma.

## Files
`crates/game` (game screen, settings). Small; pairs with 0032 and 0045's
meeting layout.
