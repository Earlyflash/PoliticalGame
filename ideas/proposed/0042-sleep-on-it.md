---
title: "Sleep on it": defer a decision, at a price
kind: mechanic
size: S
source: design-doc
priority: P2
---

## Why
Real leaders stall. Today every dilemma must be answered the quarter it
lands. A "defer" choice adds a real tactic (buy time for a better moment)
with a real cost, and makes "doing nothing" a visible decision.

## What
- **Sim:** every dilemma gets an implicit "Defer" option (unless the
  content sets `deferrable = false`). Deferring re-queues it 1–2 quarters
  later with escalated stakes: an optional `[dilemma.deferred]` block
  (extra text, bigger effects) and a default small `stability`/`press`
  cost. A dilemma can be deferred once. Schema field, validator, test.
- **Bots:** greedy may defer, so balance shows whether it's abused.
- **GUI:** a quieter "Sleep on it" button under the options.

## Files
`crates/sim` (schema, `game.rs`, `balance.rs`), a few `deferred` blocks in
dilemma files, the dilemma widget in `crates/game`. Clashes with 0020
(urgent dilemmas must set `deferrable = false`).

## Done when
- Test: a deferred dilemma returns once, with the escalated block.
- No new dominant "defer" in the balance report. `scripts/check.sh` passes.
