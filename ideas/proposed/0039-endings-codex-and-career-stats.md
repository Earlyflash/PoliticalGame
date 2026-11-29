---
title: Endings archive, dilemma codex and career stats
kind: ui
size: S
source: human
priority: P3
depends_on: [0031]
---

## Why
0017 recaps one game. Across games there's no memory: the player can't see
which endings they've reached, which dilemmas they've never met, or how
their record stands. These give a reason to play again and something to
collect.

## What
- **Endings archive:** every ending (election loss per term, each collapse,
  cabinet collapse, retirement, coup) with locked ones shown as "???".
- **Codex:** every dilemma seen, with the options you've chosen across runs
  and the share of your games that picked each. Unseen dilemmas show only
  their arc.
- **Career stats:** games played, won, average lean, most-resigned minister,
  best vote share.
- Stored in a profile file next to the settings (not in `crates/sim`);
  reachable from the main menu (0031).

## Files
`crates/game` (new screens, profile file). Depends on 0031; shares the save
folder with 0014 and 0032. Steam achievements (0036) can read the same
profile.

## Done when
- After two seeded autoplay games, the archive, codex and stats show them.
- Screenshots of each screen.
- `scripts/check.sh` passes.
