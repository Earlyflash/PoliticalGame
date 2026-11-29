# Changelog fragments

Every PR with a user-facing change adds **one new file** here instead of
editing `CHANGELOG.md`. New files never conflict, so parallel PRs merge
cleanly. At release time `scripts/prepare-release.sh` folds all fragments into
`CHANGELOG.md` under the new version and deletes them.

- **Name:** your branch's feature name, e.g. `changes/central-bank.md` for
  `feat/central-bank`. Any unique `*.md` name works.
- **Content:** one or more Keep a Changelog sections, each a `### ` heading
  (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed` or `Security`)
  followed by bullets written for players and testers:

  ```md
  ### Added

  - The central bank: the Governor can warn you off a spending spree, and
    ignoring her can cost you the currency.
  ```

- No user-facing change (CI, refactors, docs for contributors): no fragment.

Preview the next release's notes with `scripts/changelog.sh`. `check.sh` runs
it too, so a malformed fragment fails the gate.
