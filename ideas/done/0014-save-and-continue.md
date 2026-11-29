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

## Outcome
Implemented on `feat/save-and-continue`.

- `sim::save`: `SaveGame { format, content_version, seed, state }` with
  `to_json` / `from_json`, plus `Game::to_save` and `Game::from_save`. No file
  I/O in `sim`. `SAVE_FORMAT` (now 1) is checked before the rest of the file is
  read, so a later state change (e.g. 0016's meter trends) can bump it and add
  a migration there. New `GameState` fields with `#[serde(default)]` load from
  old saves without a bump.
- Content version: `Content::version()`, a 64-bit FNV-1a hash of the world and
  every dilemma (sorted by id) as canonical JSON. A save made against other
  content is refused with a clear message on the title screen.
- `GameState` now records the starting `seed`.
- GUI: autosave after every decision (write-then-rename) to the platform data
  folder, `LEADER_SAVE_DIR` to override; **Continue** on the title screen with
  a "Term 1, Quarter 3 · 2 decisions taken" summary; save removed on game over.
  `--continue` resumes straight from the command line. Automated runs
  (`--autoplay` / `--screenshot`) don't touch the real save unless
  `LEADER_SAVE_DIR` is set.
- Tests (`crates/sim/tests/save.rs`): for 4 seeds × 4 save points, a game saved
  to JSON, reloaded and played on is identical to an uninterrupted one, report
  by report; plus refusal of changed content, unknown formats and garbage.
- Balance: byte-identical `polsim balance --json` before and after.
- Not done: `polsim play --save` (optional). The save folder is worked out
  in a few lines rather than with the `directories` crate; swap that in later
  if Steam Cloud needs a specific path.
