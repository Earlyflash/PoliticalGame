---
title: Accessibility: colours, fonts, controls and controllers
kind: ui
size: M
source: human
priority: P2
depends_on: [0018, 0032]
---

## Why
A text-heavy game should be comfortable for as many players as possible,
and Steam Deck and controller support is expected. 0018 covers number
keys and text size; this covers the rest.

## What
- **Colour:** a colourblind-safe palette for meters, good and bad changes
  and the for and against advice (never colour alone: add ▲▼ and ✔✘).
  A high-contrast theme.
- **Font:** a choice of the default font and a dyslexia-friendly font
  (an openly licensed one), plus line spacing.
- **Controls:** rebindable keys, saved with the settings.
- **Controller:** full gamepad navigation (`gilrs` crate), on-screen button
  prompts, tested at Steam Deck size (1280×800).
- All settings live in the options screen (0032).

## Files
`crates/game` (style, input, options). Depends on 0018 and 0032; do after
them.

## Done when
- A full game can be played with a controller only.
- Screenshots of the colourblind palette and the alternative font.
- `scripts/check.sh` passes.
