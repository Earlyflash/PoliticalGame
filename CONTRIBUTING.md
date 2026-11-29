# Contributing

`CLAUDE.md` is the contract for game rules, content and determinism. This file
covers how changes get into `main`. Humans and automation agents follow the
same rules.

## Branches

- Name every branch after its feature: `feat/<feature>` for new work,
  `bugfix/<feature>` for fixes, `admin/<feature>` for tooling and
  housekeeping (e.g. `feat/flood-arc`, `bugfix/approval-clamp`,
  `admin/release-v0.2.0`).
- Never use auto-generated names such as `claude/...` or `auto/...`.
- Branch from the latest `main`, and rebase on `main` before asking for review.
- Never force-push `main`. Force-pushing your own feature branch after a rebase
  is fine.

## Commits and PR titles

Use [Conventional Commits](https://www.conventionalcommits.org/):

| Type | For |
|---|---|
| `feat:` | New gameplay, content or features |
| `fix:` | Bug fixes |
| `docs:` | Documentation only |
| `refactor:` | Code changes that don't change behaviour |
| `test:` | Adding or fixing tests |
| `admin:` | Tooling, CI, dependencies, releases, repo housekeeping |

An optional scope is fine (`feat(content): add flood arc`), and `!` marks a
breaking change (`feat!: new save format`). The PR title must follow the same
format, because it becomes the squash-merge commit message. CI checks it.
`admin:` used to be called `chore:`; CI still accepts `chore:` for older PRs.

## Pull requests

- One idea or fix per PR. Keep it small and focused.
- Ideas are GitHub issues of type **Idea** with the fields Priority, Effort,
  Area and Overnight-Safe, and an optional `Depends on: #N` line (format in
  `ideas/README.md`). Adding or re-ranking an idea needs no PR.
- Before starting an idea, set its Stage to In progress (or label it
  `in-progress`) and comment with your branch. Never start an issue that is
  already claimed or linked to an open PR.
- A `feat:` or `fix:` PR must link its issue: `Closes #N` in the body (or
  `Part of #N` for one step of a bigger idea). CI checks it. Idea PRs also
  have an `## Outcome` section. Merging closes the issue; if a PR is closed
  unmerged, set its issue back to Todo (or remove `in-progress`).
- Fill in the PR template: what changed, before/after
  `polsim balance --json` numbers, and a screenshot for UI changes.
- `./scripts/check.sh` must pass, locally and in CI.
- Describe user-facing changes in a new fragment, `changes/<feature>.md`
  (see `changes/README.md`). Don't edit `CHANGELOG.md`.
- Leave the shared generated files to the release PR, so parallel PRs don't
  conflict: don't commit `docs/DECISION_TREE.md`, and don't tighten the
  RATCHET values in `balance.toml` (never loosen them either).
- Merging is manual and code changes always get human review.
- PRs are squash-merged, and the branch is deleted after merge.

## Hygiene

- Never commit secrets, `.env` files, keys or build output (`target/`,
  `dist/`). Keep `.gitignore` current when you add tooling that writes files.

## Releases

- Versions follow [SemVer](https://semver.org/) and are tagged `vMAJOR.MINOR.PATCH`
  (first release: `v0.1.0`).
- To release: run `scripts/prepare-release.sh <version>`, merge that PR,
  then tag the merge commit from your own machine with `scripts/tag-release.sh [version]`
  (no version means the latest tag's patch + 1; it asks before pushing).
  The Release workflow builds Windows and Linux archives and publishes a
  GitHub Release. Full steps in [RELEASING.md](RELEASING.md). Agents never push tags.
