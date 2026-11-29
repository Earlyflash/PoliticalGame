<!--
PR title: Conventional Commits, e.g. `feat: add flood arc` or `fix: clamp approval at 0`.
It becomes the squash-merge commit message. One idea or fix per PR; keep it small.
-->

## What changed

<!-- What and why, in a few lines. Link the idea file if there is one (ideas/done/NNNN-*.md). -->

## Balance

<!-- Before/after numbers from `cargo run --release -p polsim -- balance --json`.
     Write "No sim or content change" if neither crates/sim nor content/ was touched. -->

| Policy | Win rate before | Win rate after | Dominant options before | Dominant options after |
|---|---|---|---|---|
|  |  |  |  |  |

## Screenshot

<!-- UI changes only:
     xvfb-run -a cargo run -p game -- --seed 3 --autoplay 2 --estimates --screenshot shot.png
     Delete this section if the UI did not change. -->

## Checklist

- [ ] `./scripts/check.sh` passes locally (default `BALANCE_RUNS`)
- [ ] Branch is `feat/<feature>` or `bugfix/<feature>` and rebased on `main`
- [ ] PR title and commits follow Conventional Commits
- [ ] User-facing change described in a new `changes/<feature>.md` fragment (not in `CHANGELOG.md`)
- [ ] Content changes: every option has a `why`, an `outcome`, a minister against it and an honest `lean`; no dangling flags
- [ ] `balance.toml` and `docs/DECISION_TREE.md` not edited (both are updated at release)
- [ ] Idea moved to `ideas/done/` with an `## Outcome` section (if this implements an idea)
- [ ] No secrets, `.env` files or build output committed
