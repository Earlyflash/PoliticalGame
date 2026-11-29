---
title: Opinion polls with error margins you can pay to tighten
kind: mechanic
size: M
source: human
---

## Why
With exact faction approvals hidden (0022), the player needs a way to
estimate them, as real governments do. Polls with a margin of error make
the election a tense unknown, and paying for a better poll is a nice small
trade-off: treasury for certainty.

## What
- **Sim:** a `poll(quality)` that returns each faction's approval and the
  projected vote, each with seeded noise from `sim::rng::Rng` (so it stays
  deterministic). Quality tiers in `world.toml`, e.g. cheap: ±6 for free
  once a year; standard: ±3 for `treasury -1`; private: ±1 for
  `treasury -3`. Polls are an action between dilemmas, not a dilemma.
- **GUI:** a "Commission a poll" button; results show as ranges ("Workers
  44–56%"); the last poll stays visible, greying out as it ages.
- **Balance bots:** keep seeing the true values (or poll at fixed times)
  so balance numbers stay comparable.

## Files
`crates/sim/src/game.rs` (+ schema in `content.rs`, validator, test),
`content/world.toml`, `crates/game`. **Overlaps 0022 (hidden stats)**: build
after it. Shares `GameState` with 0014 and 0016.

## Done when
- A test shows the same seed gives the same poll, and a tighter tier gives
  a smaller error on average.
- Screenshot of a poll result.
- `scripts/check.sh` passes; balance within bands.
