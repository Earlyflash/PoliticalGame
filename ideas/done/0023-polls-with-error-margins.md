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

## Outcome
Done in `feat/polls-error-margin`. `[polls]` in `world.toml` holds
`stale_after` and a list of tiers (`margin`, `cost`, `cooldown`): street ±6
free once a year, standard ±3 for `treasury -1`, private ±1 for
`treasury -3`. `Game::commission_poll` takes no turn, allows one poll per
quarter, refuses a cost that would cross a fail line, and logs the cost in
the chronicle. Noise is triangular and bounded by the margin, from its own
`Rng` seeded by (seed, turn, tier), so the true value is always inside the
range and polling never shifts the main random stream. The validator
requires tiers loosest first, each tighter and dearer, and no positive
costs, so certainty is always a trade. The GUI shows an "Opinion polls"
section (hidden stats only) with a figure and margin ("Workers 63% ±3") that fade as they age, band words
on hover, and `--poll <tier>` for screenshots. Bots don't poll, so balance
numbers are unchanged. Polls are kept in `GameState` (serde default, so old
saves still parse).
