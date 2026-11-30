### Added

- Replay files for bug reports: every finished game leaves
  `last-game.replay.json` next to the save (seed, content version and every
  decision and poll). Attach it to a bug report and it rebuilds your game
  exactly.
- `polsim replay <file>` prints a recorded game turn by turn, and
  `polsim play --record <file>` records a terminal game.
- `leader --replay <file> --autoplay N` steps through a replay to any turn,
  so a screenshot can be taken there.
