---
title: Track balance metrics over time
kind: mechanic
size: S
source: design-doc
---

## Why
`docs/AUTOMATION.md` lists "Track balance metrics over time (append JSON to
`reports/`)" as a next step. With several agent PRs landing in parallel,
nobody can see whether the game is drifting: win rates, dominant options and
never-fired content are only compared before/after inside one PR
description. A history file makes regressions and the RATCHET trend
visible, and gives the ideate step a better signal than one snapshot.

## What
- Add a `polsim balance --history <file>` flag (or a `polsim history`
  subcommand) that appends one compact JSON line per policy to
  `reports/balance-history.jsonl`: the git commit (passed in by the script,
  so `crates/sim` stays free of I/O), date, runs, seed, win rate, mean
  turns, ending mix, dominant count and never-fired count.
- Add `polsim history --summary` (or a small script) that prints the last N
  entries as a table, so agents and humans can see the trend.
- Have `scripts/auto/implement.sh` record a line after a green check, not
  `check.sh` itself, so local runs don't dirty the tree.
- Document it in `docs/AUTOMATION.md` and tick the checkbox.

## Files
`crates/polsim/src/main.rs`, `scripts/auto/implement.sh`, new
`reports/balance-history.jsonl`, `docs/AUTOMATION.md`. No content and no
`crates/sim` changes.

## Done when
- Running the history command twice appends two lines; the summary prints
  them.
- Output is deterministic for a fixed seed (apart from the date and commit
  fields).
- `scripts/check.sh` passes.
