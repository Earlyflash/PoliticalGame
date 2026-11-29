# Releasing

Tester builds are published as GitHub Releases by
`.github/workflows/release.yml` whenever a SemVer tag `v*` is pushed. Nothing
is released from a branch push, and agents never push tags: a human cuts every
release.

## What the workflow does

1. **verify**: the tag (e.g. `v0.1.0`) must be SemVer, must equal the
   workspace `version` in `Cargo.toml`, and `CHANGELOG.md` must have a
   non-empty `## [0.1.0]` section. Otherwise it stops before building.
2. **build**, on Windows and Linux (Ubuntu 22.04, for an older glibc):
   `scripts/check.sh` (the same gate as CI), then `scripts/package.sh`, then
   an archive:
   - `the-weight-of-office-v0.1.0-windows-x86_64.zip`
   - `the-weight-of-office-v0.1.0-linux-x86_64.tar.gz`

   Each holds `leader`/`leader.exe`, `content/` (dilemmas, world, portraits),
   a tester `README.md` (from `docs/TESTERS.md`) and `CHANGELOG.md`.
3. **publish**: creates the GitHub Release with both archives and
   `SHA256SUMS.txt`. The notes are the version's `CHANGELOG.md` section
   (`scripts/release-notes.sh`) plus a short note for testers. A tag with a
   suffix such as `v0.2.0-rc.1` is marked as a pre-release.

## Cutting a release

```sh
git switch main && git pull
git switch -c chore/release-v0.2.0
scripts/prepare-release.sh 0.2.0     # see below
git diff                             # read the notes as testers will see them
git commit -am "chore: release v0.2.0"
git push -u origin chore/release-v0.2.0   # open a PR, let CI pass, squash-merge it

git switch main && git pull
scripts/tag-release.sh 0.2.0         # asks y/N, then tags and pushes: starts the Release workflow
```

`scripts/tag-release.sh` runs on your own machine, since cloud sessions can't
push tags. The version is optional (`0.2.0` or `v0.2.0`); without it the
script bumps the patch number of the latest `vX.Y.Z` tag (`v0.0.1` → `v0.0.2`).
Before it asks, it checks that you are on `main` with a clean tree and no
unpushed or unpulled commits, that the tag is new locally and on `origin`,
and that `Cargo.toml` and `CHANGELOG.md` are at that version (the same checks
as the workflow's verify job), so a tag that would fail is never pushed. By
hand it is `git tag -a v0.2.0 -m "v0.2.0" && git push origin v0.2.0`.

`prepare-release.sh` does, in one commit, everything PRs no longer do (so
they don't conflict with each other):

- folds every fragment in `changes/` (and anything left under
  **Unreleased**) into a `## [0.2.0] - date` section of `CHANGELOG.md`, and
  deletes the fragments; preview it first with `scripts/changelog.sh`;
- tightens the RATCHET values in `balance.toml` to what the content now
  achieves (`polsim balance --tighten`: only ever tighter, rounded to leave a
  little room, never past the target in the comment);
- regenerates `docs/DECISION_TREE.md`;
- bumps the version in `Cargo.toml` / `Cargo.lock`.

Watch it under **Actions → Release**. When it finishes, the release page is
`https://github.com/Earlyflash/TheWeightOfOfficeGame/releases/tag/v0.2.0`; send
testers that link.

### First release (v0.1.0)

`Cargo.toml` is already at `0.1.0`, so `prepare-release.sh 0.1.0` leaves the
version alone and does the other three steps. Same steps as above.

### If it fails

- **verify failed**: fix `Cargo.toml`/`CHANGELOG.md` in a PR, then move the
  tag: `git tag -d v0.2.0 && git push origin :refs/tags/v0.2.0`, retag the
  new merge commit and push it again.
- **build failed**: the gate broke on that commit; fix on `main` and retag
  as above. No release is created if any build fails.
- **Bad release already published**: delete it on GitHub (and the tag), or
  publish a patch version. Prefer a new patch version once testers have it.

## Unsigned binaries

Builds are not code-signed yet, so testers will see:

- **Windows**: SmartScreen "Windows protected your PC" on first run (click
  **More info → Run anyway**). The warning appears for every new version until
  the binary is signed with a code-signing certificate and has built up
  reputation. Some antivirus tools may flag unsigned executables too.
- **Linux**: no warning, but some file managers won't run a file without the
  executable bit, so testers should extract with `tar`, not a GUI tool that
  drops permissions, or `chmod +x leader`.

Code signing (an Authenticode certificate for Windows) is out of scope for
tester builds. Steam distribution does not require it.
