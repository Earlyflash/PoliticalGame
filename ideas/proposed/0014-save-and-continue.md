---
title: Save and continue a game
kind: mechanic
size: M
source: design-doc
---

## Why
A two-term game is ~23 quarters of reading. Today closing the window loses
the run, and there is no "Continue" on the title screen. Any Steam release
needs this. The sim is already built for it: `GameState` derives
`Serialize`/`Deserialize` and its comment says "save games = this struct +
content version", but nothing writes or reads one.

## What
- `sim`: a `SaveGame { content_version, seed, state }` type and
  `Game::from_save(content, save) -> Result<Game, …>` that refuses (with a
  clear error) when the content version no longer matches. No file I/O in
  `sim`; it just converts to and from a serialisable value. Add a round-trip
  test: play N turns, save, load, play the same choices, and assert the
  results are identical to an unsaved run (determinism, rule 3).
- Content version: a hash of the loaded content, computed deterministically
  (sorted ids), or a `version` field in `world.toml`.
- `game`: autosave after every decision to the platform data dir
  (`dirs`/`directories` crate, or next to the executable for now); a
  "Continue" button on the title screen when a save exists; delete the save
  on game over.
- `polsim play --save <file>` is optional.

## Files
`crates/sim/src/game.rs` (+ a new `save.rs`), `crates/game` title screen and
app struct. Light overlap with any other `crates/game` PR; run after 0013.

## Done when
- The round-trip determinism test passes.
- In the GUI, quitting mid-game and relaunching offers Continue and resumes
  on the same quarter with the same dilemma (screenshot of the title screen).
- `scripts/check.sh` passes; the balance numbers are unchanged (pure
  addition).
