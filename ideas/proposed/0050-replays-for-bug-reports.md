---
title: Replay files for bug reports and testing
kind: mechanic
size: S
source: design-doc
priority: P2
---

## Why
"Same seed + same choices = same game" is in the design, but there's no
file format for "same choices". A tiny replay file (seed, content version,
list of choices) lets testers attach a run to a bug report and lets agents
reproduce it headlessly.

## What
- **Sim:** a `Replay { content_version, seed, choices }` type and
  `Replay::run(content) -> Game`, with a test that a replay reproduces the
  final state exactly. No file I/O in `sim`.
- **polsim:** `polsim replay <file>` prints the game turn by turn.
- **GUI:** write the replay next to the crash log (0037) and on game over;
  `--replay <file>` with `--autoplay` steps through it, so a screenshot
  can be taken at any turn.

## Files
`crates/sim` (new `replay.rs` + test), `crates/polsim`, `crates/game`
startup args. Reuses the content version from 0014 saves. Pairs with 0037.

## Done when
- Test: replay reproduces the final state. `polsim replay` works.
- `scripts/check.sh` passes.
