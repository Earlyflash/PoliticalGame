# The Weight of Office — agent guide

A political-leader simulation game (working title). Native desktop game for
**Windows and Linux**, to ship on **Steam**. Much of the development is meant
to be done by automated agents; this file is their contract.

## Layout

| Path | What |
|---|---|
| `crates/sim` | Deterministic simulation core. **All game rules live here.** No I/O except content loading. |
| `crates/polsim` | Headless CLI: `validate`, `balance`, `play`, `list`. |
| `crates/game` | Desktop front-end (egui/eframe). A thin view over `sim::Game`. Binary name `leader`. |
| `content/` | Game data (TOML). `world.toml` + `dilemmas/*.toml`. Schema: `docs/CONTENT.md`. |
| `balance.toml` | Balance targets — the fitness function for content changes. |
| `ideas/` | Idea backlog for the automation loop (`proposed/` → `done/`). |
| `docs/` | Design, prototypes, content schema, automation pipeline. |

## Rules

1. **`./scripts/check.sh` must pass before you finish.** It runs fmt, clippy
   (`-D warnings`), tests, content validation and the balance check.
2. **Prefer content over code.** If an idea can be expressed in TOML, do that.
   Only touch `crates/sim` when the content schema genuinely can't express it,
   and then add the schema field, validator check, and a test together.
3. **Determinism is sacred.** No `HashMap` iteration order, wall-clock time or
   unseeded randomness inside `crates/sim`. Use `sim::rng::Rng`.
4. **Never loosen `balance.toml` to make a change pass.** Values marked
   RATCHET may only move toward their target. If your change can't meet the
   targets, rework the change.
5. **The country is fictional** (the Republic of Calder and its neighbours).
   No real politicians, parties, countries' current leaders, or real
   broadcasters/companies. Real-world *issues* are fine; keep the tone
   even-handed — every option should be defensible by someone.
6. Dilemma writing: 2–4 sentences of text (< 700 chars), 2–4 options, labels
   < 60 chars, every option must cost something. Give delayed effects a `text`.
7. UI changes: verify with a screenshot, e.g.
   `cargo run -p game -- --seed 3 --autoplay 2 --estimates --screenshot /tmp/shot.png`
   then look at the PNG.

## Useful commands

```sh
cargo run -p polsim -- validate
cargo run --release -p polsim -- balance --runs 3000          # human-readable
cargo run --release -p polsim -- balance --json --policies greedy  # for agents
cargo run -p polsim -- play --seed 7 --reveal                 # terminal play
cargo run -p game                                             # the GUI
```
