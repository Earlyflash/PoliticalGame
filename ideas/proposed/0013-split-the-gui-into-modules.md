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
