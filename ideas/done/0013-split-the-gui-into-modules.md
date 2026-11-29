---
title: Split the GUI into modules so UI work can run in parallel
kind: ui
size: S
source: design-doc
---

## Why
The whole desktop front-end is one 806-line `crates/game/src/main.rs`:
title screen, game screen, meters panel, log panel, dilemma card, report
card, game-over card, styling and screenshot code. Every UI idea (pixel-art
ministers, election night, save/continue, trends, recap) has to edit this
file, so any two UI PRs will conflict. Do this **first**, before the other
UI ideas.

## What
A pure refactor with no visible change:
- `main.rs`: args, `main()`, app struct, screen switching.
- `screens/title.rs`, `screens/game.rs`, `screens/game_over.rs`.
- `widgets/` (or `panels.rs`, `cards.rs`): meters panel, log panel,
  dilemma card, report card, `card`, `big_button`, `meter_bar`.
- `style.rs`: colours (`ACCENT`, `MUTED`, …) and `setup_style`.
- `screenshot.rs`: `--screenshot` / `save_png` handling.

## Files
`crates/game/src/**` only. Coordinate with the pixel-art ministers thread:
whichever lands second rebases onto the other.

## Done when
- `main.rs` is under ~200 lines; no behaviour change.
- The `--seed 3 --autoplay 2 --estimates --screenshot` PNG looks the same
  before and after (attach both).
- `scripts/check.sh` passes.

## Outcome
Done as a pure move of code; no logic was edited. `main.rs` is now 194
lines (args, `main()`, `LeaderApp`, screen switching). The rest lives in:

- `style.rs`: colours and `setup_style`.
- `screenshot.rs`: `--screenshot` handling and `save_png`.
- `screens/title.rs`, `screens/game.rs`, `screens/game_over.rs`.
- `widgets/mod.rs`: shared helpers (`card`, `big_button`, `meter_bar`,
  `section`, `changes_row`, `when`, `short_role`, `advisor_name`).
- `widgets/meters.rs`, `widgets/log.rs`, `widgets/dilemma.rs`,
  `widgets/report.rs`: one file per panel or card, so UI ideas that touch
  different parts of the screen no longer conflict.

Screenshots of the title, dilemma, report and game-over screens were taken
before and after with the same seed. Title, report and game-over are
byte-identical; the dilemma screen differs only in a 2px strip where the
scroll bar fades in, which also varies between two runs of the same build.
