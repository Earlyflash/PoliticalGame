---
title: Turn the desk into a pixel-art scene
kind: ui
size: M
source: design-doc
priority: P0
depends_on: [0051]
---

## Why
The game is called "The Desk" but looks like panels of text and bars. A
drawn office, with the dilemma as a folder on the desk, ministers standing
around it and the window behind you, would give it identity and make
screenshots sell it on Steam.

## What
- **First step (Paul's feedback):** the current screen is too horizontal.
  Seat the minister portraits side by side, as in a meeting around a table,
  with each minister's speech bubble directly above their head. Show each
  decision in a pixel-art cabinet meeting room: a table with every minister
  seated at it, saying their piece in turn. Ship this on its own before the
  rest of the scene. The live, interrupting version is the 0053 cabinet
  room prototype; this static room is the base it would build on.
- A pixel-art office background behind the central panel: desk, window,
  flag, phone, in-tray.
- The dilemma appears as an opened folder; options as stamped slips;
  the chronicle as a notebook; meters as gauges or files on a shelf.
- Clicking the phone opens polls (0023); the in-tray shows deferred
  dilemmas (0042).
- Keep the plain layout as a "classic" option in settings for readability
  and accessibility.

## Files
`crates/game` (screens/game.rs, widgets, new art in
`crates/game/assets/`). **Depends on 0051** (pixel-art rendering). Clashes
with any other game-screen UI work; run alone.

## Done when
- Before/after screenshots at 1280×800 and 1920×1080.
- `scripts/check.sh` passes.
