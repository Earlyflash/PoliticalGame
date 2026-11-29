---
title: Campaign promises you are held to
kind: mechanic
size: M
source: design-doc
priority: P2
depends_on: [0015]
---

## Why
Elections happen every 12 quarters, but there is no campaign: the vote is
simply counted. A short campaign before each election, where you make 1–2
promises, gives the end of a term a climax and makes the next term
personal: break a promise and the voters remember.

## What
- **Content:** a `campaign.toml` of promise cards ("No new taxes",
  "Build 50,000 homes", "Leave the bloc"), each a normal dilemma marked
  `campaign = true`, drawn in the last quarter of a term, with an immediate
  vote boost to the factions it courts and a `promise_*` flag.
- **Sim:** promise flags turn into "broken" when the player later picks an
  option tagged as breaking them (`breaks = ["promise_no_tax"]` on an
  option); breaking costs those factions and press, with a "because of"
  line in the log. Schema field, validator check, test.
- **GUI:** promises listed under the vote projection.

## Files
`crates/sim` (schema, validator, `game.rs`), new
`content/dilemmas/campaign.toml`, a few `breaks` tags on existing options
(e.g. the budget's tax rise), `crates/game` top bar. **Fits with 0015
(election night)**, which can show the promises that won or lost the
election. Light overlap with existing dilemma files via the `breaks` tags.

## Done when
- A test shows a broken promise costing the right factions.
- Campaign cards fire before each election in greedy runs.
- `scripts/check.sh` passes.
