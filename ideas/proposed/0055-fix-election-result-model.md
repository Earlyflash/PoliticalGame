---
title: Fix the election result: approval is not vote share
kind: mechanic
size: M
source: playtest
priority: P0
---

**High priority.** Paul lost on "45.4% — DEFEATED" with every faction at
42–57 approval, and couldn't tell why. In most multi-party systems 45% is a
landslide.

## Why (what the code does)
`projected_vote()` in `crates/sim/src/game.rs` is the **weighted mean of
faction approval**, not a vote share. The election adds noise
(`election_noise = 3.0`) and you win if it is `>= win_threshold = 48.0`.
Paul's factions give 44×0.3 + 49×0.2 + 42×0.2 + 50×0.2 + 57×0.1 = **47.1**;
noise of −1.7 made 45.4, which is below 48. The game then labels an approval
average as "% of the vote", which reads like a big win.

## What
- **Model a real multi-party result.** Turn approval into votes for your
  party against 2–3 fictional opposition parties (each with a faction
  profile), so 38% can win a plurality and 45% is a strong result. Win if
  you can form a government: most seats, or a coalition over half.
- **Seats per region**, using the regions from 0015: each region's faction
  mix gives its vote, and a simple seat rule (e.g. proportional by region)
  gives seats. Tie the swingometer and the map in 0015 to this.
- **Explain the result**: show the vote, the seats, the coalition needed,
  and the two factions that cost you most.
- Re-tune: balance bands (win rates) must still hold.

## Files
`crates/sim` (election, schema, validator, tests), `content/world.toml`
(parties, regions), the election card in `crates/game`. **Overlaps 0015**
(regions, election night) and 0064 (faction matrix): do this first, then
0015 uses its seats.

## Done when
- A test reproduces Paul's case and shows a sensible, explained result.
- The election card says why you won or lost. `scripts/check.sh` passes
  without loosening `balance.toml`.
