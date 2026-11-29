---
title: Screen transitions and animated meters
kind: ui
size: S
source: human
priority: P2
---

## Why
Every change in the GUI is instant: a new dilemma appears, meters jump to
their new values. Small motion makes cause and effect readable (you see
Treasury drop when you choose) and makes the game feel finished.

## What
- Fades or slides between title, menu, desk, report and game over.
- Meters animate to their new value over ~0.4 s, flashing red or green
  with the change shown as a floating "+3" / "−5".
- The dilemma card slides in like a file dropped on the desk; the
  minister portraits react (the speech bubbles already exist).
- A "reduce motion" option in the options screen (0032) turns all of this
  off. `--screenshot` captures the settled state.
- The Esc pause menu is already part of 0018 / 0032; not repeated here.

## Files
`crates/game` widgets (meters, dilemma, report) and screen switching. Light
overlap with 0016 (meter trends) in the meters widget; do one at a time.

## Done when
- A short recording or before/after screenshots show the animations.
- Reduce motion turns them off.
- `scripts/check.sh` passes.
