---
title: Ministers who act on their own agendas
kind: mechanic
size: M
source: design-doc
priority: P1
---

## Why
Ministers today only react: their confidence goes up or down until they
resign. `docs/PROTOTYPES.md` lists the next step for "The Cabinet":
ministers with personal arcs, such as a leak or a leadership challenge from
your own finance minister. Now that ministers are on screen as characters,
they should also *do* things.

## What
- **Sim:** a minister whose confidence stays below a threshold for N
  quarters (in `world.toml` `[cabinet]`) sets a flag such as
  `disloyal_finance`. Content then reacts to it: a leak, a public split, or
  a leadership challenge.
- **Content:** 2–3 cabinet dilemmas read those flags, e.g. "Moravec briefs
  against you": sack her (resignation cost) / bring her back in with a
  concession / call a confidence vote in the party.
- A minister with high confidence can also step in for you once a term (a
  loyal ally absorbs a scandal).

## Files
`crates/sim/src/game.rs` cabinet code (+ schema, validator, test),
`content/world.toml`, a new `content/dilemmas/cabinet.toml`. The speech
bubbles (already on main) can show the leak.

## Done when
- A test shows a minister turning disloyal after N quarters of low
  confidence, deterministically.
- The new dilemmas fire in greedy runs. `scripts/check.sh` passes.
