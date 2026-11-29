---
title: Keyboard play and readable text at Steam Deck size
kind: ui
size: S
source: design-doc
priority: P2
depends_on: [0032]
---

## Why
`docs/DESIGN.md` targets Steam Deck (1280×800, keyboard or gamepad
emulation) but the GUI has no keyboard input at all: you can't pick an
option with 1–4 or continue with Enter, and there's no text-size setting.
This is a text-heavy game, so reading comfort is a core feature.

## What
- Keys `1`–`5` pick the matching option, `Enter`/`Space` continues past the
  report card, `Esc` opens a small pause menu (resume, settings, quit to
  title). Show the number on each option button.
- A text-size setting (e.g. 90% / 100% / 125% / 150% via egui
  `zoom_factor`), stored with the window settings.
- Check the layout at 1280×800 and at 125%: no clipped option text, the log
  panel collapsible on narrow widths.

## Files
`crates/game` input handling, option buttons and style. Run after 0013.
Touches the dilemma card, as does the pixel-art ministers work, so land one
before the other.

## Done when
- A full game can be played without the mouse.
- Screenshots at 1280×800 at 100% and 150% are attached and nothing is
  clipped.
- `scripts/check.sh` passes.
