---
title: A welcoming title screen and main menu
kind: ui
size: S
source: human
priority: P1
depends_on: [0051]
---

## Why
Paul's idea: the game should open somewhere welcoming, like a finished
Steam game, rather than straight onto a page of buttons. The title screen
today (`crates/game/src/screens/title.rs`) is the game's title, "Take the
oath", "Quit" and, since save-and-continue (0014), a "Continue" button.

## What
- **Splash:** full-window art in the pixel-art style used for the
  ministers (e.g. the presidential palace at dusk, or a desk with the
  morning papers), the game title, and a pulsing "Press any key". Any key,
  click or gamepad button continues.
- **Main menu:** New game, Continue (only when a save exists; reuse the
  0014 save code), Options (0032), Quit. Keyboard and gamepad navigation.
- A short fade between splash, menu and game. Remember nothing new: the
  splash shows on every launch.
- Keep `--autoplay` / `--screenshot` skipping the splash so the
  screenshot check still works.

## Files
`crates/game/src/screens/title.rs` (split into splash + menu), maybe new
art under `crates/game/assets/`. Depends on 0014 (done). Overlaps 0018
(keyboard navigation) and 0029 (scenario picker sits under New game), so
do one at a time.

## Done when
- Screenshots of the splash and the menu, with and without a save.
- `scripts/check.sh` passes.
