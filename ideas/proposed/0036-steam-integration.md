---
title: Steam extras: achievements, cloud saves, rich presence and store art
kind: mechanic
size: M
source: human
priority: P3
---

## Why
`docs/DESIGN.md` plans Steam integration behind a `steam` cargo feature but
nothing exists yet. Achievements and cloud saves are what Steam players
expect, and the store page needs art before launch.

## What
- **Feature flag:** `steamworks` crate behind `--features steam`, so dev
  and CI builds don't need the SDK.
- **Achievements:** defined in data (`content/achievements.toml`) as
  conditions on endings and flags, e.g. "Survived a coup attempt", "Never
  raised taxes", "Two terms without a resignation". Checked in `crates/sim`
  (deterministic, testable) and unlocked by the GUI.
- **Cloud saves:** point the 0014 save and the settings file at Steam
  Cloud paths.
- **Rich presence:** "Term 1, Quarter 7 — 52% in the polls".
- **Store art:** a checklist in `docs/STEAM.md` (capsule sizes, five
  screenshots from `--screenshot`, a trailer plan). Art itself is a human
  task.

## Files
`crates/game` (steam module), `crates/sim` (achievement checks + test), new
`content/achievements.toml`, `docs/STEAM.md`, `scripts/package.sh`. Depends
on 0014 (done).

## Done when
- Default builds and `check.sh` work without the Steam SDK.
- Achievement conditions have tests.
- `scripts/check.sh` passes.
