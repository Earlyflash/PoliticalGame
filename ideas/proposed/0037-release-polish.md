---
title: Release polish: credits, version, crash log and quit confirmation
kind: ui
size: S
source: human
priority: P2
depends_on: [0031]
---

## Why
Small things that make a build feel finished and make testing easier: a
version on screen so bug reports say which build, a crash log testers can
send, and no lost games from a stray click on Quit.

## What
- **Version:** the crate version and short git hash (set at build time) in
  a corner of the title screen and in the crash log.
- **Crash log:** a panic hook writes the panic message, backtrace, version
  and current seed and turn to a `crash-<time>.log` in the config folder,
  and the next launch offers to open the folder.
- **Quit confirmation:** "Are you sure? Your game is saved." on Quit and on
  closing the window mid-game.
- **Credits:** a credits screen from the main menu, read from
  `content/credits.toml`.

## Files
`crates/game` (main, title menu, new credits screen), `crates/game/build.rs`,
new `content/credits.toml`. Pairs with 0031 (main menu).

## Done when
- The version shows on the title screen; a forced panic writes a log.
- Screenshots of the quit dialog and credits.
- `scripts/check.sh` passes.
