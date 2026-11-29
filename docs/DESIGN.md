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
2. **Consequences echo.** Delayed effects, flags and followups mean choices
   come back quarters later, often at the worst time.
3. **Coalition arithmetic.** You win elections by keeping enough of a
   weighted coalition of factions on side — not by maximising one number.
4. **Fictional country, real dilemmas.** The issues are recognisable; the
   politicians and places are not. Even-handed: each option has defenders.
5. **Endless content.** The game is built so new dilemmas can be generated,
   validated and balance-tested automatically.

## Core loop

```
draw dilemma ─▶ read advisor briefing ─▶ choose ─▶ immediate effects
     ▲                                                  │
     │       election at end of term (vote = weighted   ▼
     └──────  faction approval)  ◀── drift + delayed consequences
```

**Lose conditions:** a meter crosses a fail line (treasury default,
stability collapse, military coup) or losing an election.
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
