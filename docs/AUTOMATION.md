# Automation pipeline

Goal: a loop that finds ideas and implements them without a human in the
loop, while keeping `main` always shippable. Humans set direction (design
docs, `balance.toml` targets) and review merged results.

```
          ┌──────────────┐   ideas/proposed/*.md   ┌────────────────┐
 signals ─▶   IDEATE     ├────────────────────────▶   IMPLEMENT     │
          └──────────────┘                          │ (branch + PR)  │
   balance report,                                  └───────┬────────┘
   validator warnings,                                      │
   design docs, playtest notes                              ▼
                                                    ┌────────────────┐
                                                    │     GATES      │
                                                    │ scripts/check.sh│
                                                    │ + screenshot    │
                                                    └───────┬────────┘
                                                            ▼
                                                 review (human, for now) → merge
```

## Stages

1. **Ideate** (`scripts/auto/ideate.sh`) — Claude Code headless reads the
   design docs, the content inventory, validator warnings and the JSON
   balance report, and writes N idea files into `ideas/proposed/`. Ideas are
   small and concrete: "new dilemma chain about X", "rebalance dilemma Y
   whose option 2 is dominant", "new mechanic Z (engine)".
2. **Implement** (`scripts/auto/implement.sh <idea>`) — in a fresh git
   worktree/branch, Claude Code implements one idea, runs
   `scripts/check.sh` until green, moves the idea to `ideas/done/`, commits
   and opens a PR with the before/after balance numbers.
3. **Gates** — CI re-runs `scripts/check.sh` on Linux and Windows. Failing
   PRs are never merged.
4. **Merge** — manual for now. Once trust is established, enable auto-merge
   for content-only PRs (`content/**`, `ideas/**`) that pass CI; keep code
   changes human-reviewed.

## Why it's safe to let agents loose

- Content is data with a strict schema (`deny_unknown_fields`) and a
  validator — malformed or dangling content can't merge.
- The balance simulator is an objective fitness function: thousands of bot
  games per check catch "solved" dilemmas, dead content and difficulty drift.
- RATCHET targets in `balance.toml` mean quality can only go up. PRs never
  edit them; each release tightens them once to what the content achieves
  (`polsim balance --tighten` in `scripts/prepare-release.sh`).
- Parallel PRs don't conflict on shared files: the changelog is fragments in
  `changes/`, and `docs/DECISION_TREE.md` is regenerated at release (CI
  uploads a current copy as the `decision-tree` artifact).
- The deterministic sim makes every failure reproducible from a seed.
- `--screenshot` lets agents visually verify UI changes.

## Balance history

Every green implementation records its balance numbers in
`reports/history/<idea-slug>.jsonl` (one JSON line per bot policy: date,
base commit, runs, seed, win rate, mean turns, ending mix, dominant and
never-fired counts). `implement.sh` writes it after `check.sh` passes, so it
lands in the idea's PR; `check.sh` never writes it. Files are per idea so
parallel PRs don't conflict.

`polsim history` prints the trend as a table (with the win-rate change since
the previous entry per policy), and `ideate.sh` includes it in the signals,
so the idea generator sees drift across PRs, not one snapshot. Format:
`reports/README.md`.

## Running it

```sh
scripts/auto/ideate.sh 5                      # propose 5 ideas
scripts/auto/implement.sh ideas/proposed/xyz.md   # implement one → PR
scripts/auto/loop.sh                          # ideate + implement oldest, once
```

For unattended running, schedule `loop.sh` (cron, a systemd timer, or a
Claude Code scheduled task). Start with one run a day and read the PRs.

## Next steps

- [ ] LLM playtester: an agent plays N games via `polsim play` and writes
      qualitative notes ("this chain was boring", "tone too one-sided") into
      `ideas/proposed/` — a signal the bots can't give.
- [ ] Screenshot diffing in CI for GUI changes.
- [ ] Auto-merge content-only PRs once the reviewer trusts the loop.
- [x] Track balance metrics over time (append JSON to `reports/`).
