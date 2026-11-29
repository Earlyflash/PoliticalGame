# Reports

Everything in `reports/` is ignored by git except this file and `history/`.

## `history/` — balance metrics over time

One JSON Lines file per implemented idea (`history/<idea-slug>.jsonl`),
written by `scripts/auto/implement.sh` after `scripts/check.sh` passes. Each
line is one policy's result for that run:

```json
{"date":"2026-11-29","commit":"789a422ab","label":"0012-…","policy":"greedy",
 "runs":2000,"seed":1,"dilemmas":30,"win_rate":0.41,"mean_turns":22.3,
 "endings":{"retired":0.41,"unrest":0.2},"dominant":2,"never_fired":0}
```

- `commit` is the `main` commit the branch started from; `label` names the idea.
- `endings` are shares of games, not counts.
- Everything except `date` and `commit` is deterministic for a fixed seed.

Read it with:

```sh
cargo run --release -p polsim -- history                  # last 15 entries
cargo run --release -p polsim -- history --policy greedy --last 30
```

Record a line by hand with
`polsim balance --history reports/history/<name>.jsonl --commit "$(git rev-parse --short=9 HEAD)" --label <name>`.
Files are one per idea rather than one shared file because ideas are
implemented as parallel PRs, and a shared append-only file would conflict on
every merge.
