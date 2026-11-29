---
title: Voiced narration (spike)
kind: ui
size: M
source: human
priority: P3
depends_on: [0033]
---

## Why
Paul's idea: a voice reads the dilemmas and outcomes aloud. It makes the
text-heavy game more atmospheric and more accessible.

## What
A spike first, because this is a production and budget question as much as
a code one:
- Compare options and write the results up in `docs/`: recorded voice
  actors (best quality, high cost, re-record on every content change),
  pre-generated text-to-speech files shipped with the game (cheap,
  regenerate in a script), or the operating system's live text-to-speech
  (free, quality varies; good as an accessibility option).
- Prototype one path: an `audio/` folder keyed by dilemma id and option,
  played by the GUI with a Rust audio crate (e.g. `rodio`), and a mute or
  volume setting. Missing files fall back to silence.
- No change to `crates/sim`.

## Files
`crates/game` (audio playback, setting), a new `audio/` or `voice/`
folder, `docs/`. Run after the GUI split (PR #8).

## Done when
- A short doc recommends one approach with rough costs.
- The prototype reads at least one dilemma aloud and can be muted.
- `scripts/check.sh` passes.
