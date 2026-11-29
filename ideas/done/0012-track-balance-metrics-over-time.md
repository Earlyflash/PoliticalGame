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

## Outcome
- `polsim balance --history <file> [--commit C] [--label L] [--date D]`
  appends one compact JSON line per policy (date, commit, label, runs, seed,
  dilemma count, win rate, mean turns, ending shares, dominant and
  never-fired counts). The balance run itself is unchanged; the line is
  written from the same reports, so there is no second simulation.
- `polsim history [paths…] [--last N] [--policy P]` prints the trend as a
  table, with the win-rate change since the previous entry per policy and
  the most common non-retirement ending. Paths can be files or directories.
- Deviation from the idea: history is one file per idea,
  `reports/history/<slug>.jsonl`, not a single shared
  `reports/balance-history.jsonl`. Ideas land as parallel PRs, and every one
  appending to the end of a shared file would conflict on merge.
- `scripts/auto/implement.sh` records the entry from its post-check "after"
  run; `check.sh` never writes it. `ideate.sh` signals now include the table.
- `.gitignore` keeps `reports/history/` and `reports/README.md` tracked;
  `reports/README.md` documents the format. `docs/AUTOMATION.md` has a new
  "Balance history" section and the checkbox is ticked.
- Seeded with this PR's own entry against `main` 789a4227c.
- Tests: unit tests for the table, JSON round-trip and date maths; an
  integration test runs the command twice and checks two identical lines
  (apart from the label) and the summary.
- Balance: no content changed, so before == after (2000 runs, seed 1,
  byte-identical JSON): random 0.8% win, greedy 46.3% (4 dominant, 4 never
  fired), populist 42.8% (4 dominant, 2 never fired).
