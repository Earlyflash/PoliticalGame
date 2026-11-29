# Design

## Pitch

You are the newly elected leader of a small, fictional democracy. Every
quarter something lands on your desk — a strike, a scandal, a drought, a
border incident — and every answer costs someone something. Survive two terms
without bankrupting the state, losing the streets, provoking the generals, or
being voted out.

## Pillars

1. **No free lunches.** Every option hurts somebody. If one option is
   obviously right, the dilemma is broken (the tooling detects this).
2. **Socially taxing.** Dilemmas are about people — a grieving mother, a
   surgeon driving a van, forty ventilators for ninety patients — not just
   numbers. The player should hesitate.
3. **A government, not a genie.** Each choice comes with ministers arguing
   for and against from their department's view. Overrule them too often and
   they resign; three resignations and the government falls.
4. **Consequences echo, and are explained.** Every effect has a stated
   reason. Unintended consequences arrive later (sometimes, not always), and
   the game tells you which past decision caused them.
5. **One decision tree.** Arcs are linked by flags: what you did at the Selm
   docks shapes the nurses' strike, the protest in the square, the rail
   unions' demands. See `docs/DECISION_TREE.md`.
6. **Coalition arithmetic.** You win elections by keeping a weighted
   coalition of factions on side — not by maximising one number.
7. **Fictional country, real dilemmas.** Recognisable issues, invented
   people and places. Even-handed: each option has defenders.

### Design experiment: the press is not neutral

Every option has a hidden left/right `lean`. The game tracks your average
lean and the press slowly grows harsher on left-leaning governments
(`[politics] press_bias_left` in `world.toml`; set to 0 to disable). This
models a real-world asymmetry but may not be *fun* — it is deliberately a
single switch so it can be reverted after playtesting.

## Core loop

```
draw dilemma ─▶ read advisor briefing ─▶ choose ─▶ immediate effects
     ▲                                                  │
     │       election at end of term (vote = weighted   ▼
     └──────  faction approval)  ◀── drift + delayed consequences
```

**Lose conditions:** a meter crosses a fail line (treasury default,
stability collapse, military coup), losing an election, or the cabinet
collapsing after too many resignations.
**Win:** serve every term.

## Technical architecture

- **Rust workspace**, native binaries for Windows and Linux.
- `sim` is a deterministic, headless rules engine. Same seed + same choices =
  same game. This makes save games, replays, bug repros and Monte-Carlo
  balance testing trivial.
- `game` is a thin egui front-end. If we later want richer presentation
  (animation, art, audio), the `sim` crate can be embedded in Godot via
  godot-rust (gdext) or Bevy without rewriting rules.
- Content is TOML, loaded from `content/` next to the executable — which also
  makes Steam Workshop modding straightforward later.

## Steam notes (later)

- Integrate with the `steamworks` crate behind a cargo feature (`steam`) so
  dev builds don't need the SDK.
- Achievements map naturally to endings and flags (e.g. "Survived a coup
  attempt", "Never raised taxes").
- Steam Deck: egui works with gamepad via keyboard emulation; verify
  readability at 1280×800.
- Depots: one per OS; `scripts/package.sh` produces the folder layout.
