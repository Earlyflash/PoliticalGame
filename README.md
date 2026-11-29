# The Weight of Office *(working title)*

A political-leader simulation: run a small fictional democracy, face a
dilemma every quarter, keep your coalition together, survive two terms.
Native desktop game for Windows and Linux, targeting Steam.

![status](https://img.shields.io/badge/status-prototype-orange)

## Quick start

```sh
cargo run -p game                         # play the GUI prototype
cargo run -p polsim -- play --reveal      # play in the terminal
./scripts/check.sh                        # all quality gates
```

Requires a recent stable Rust (`rustup`, edition 2024).
Linux build deps (Debian/Ubuntu): `libxkbcommon-dev libwayland-dev libx11-dev`.

## Repo tour

- `crates/sim` — deterministic rules engine (headless)
- `crates/polsim` — validator, balance simulator, terminal player
- `crates/game` — desktop front-end (`leader` binary)
- `content/` — all dilemmas and world data (TOML) — see `docs/CONTENT.md`
- `docs/` — [design](docs/DESIGN.md), [prototypes](docs/PROTOTYPES.md),
  [automation pipeline](docs/AUTOMATION.md)
- `ideas/` — backlog the automation loop works from

See [CONTRIBUTING.md](CONTRIBUTING.md) for branch, commit and PR rules, and
[CHANGELOG.md](CHANGELOG.md) for what has changed.

## Packaging

```sh
./scripts/package.sh   # → dist/<os>/ with the binary + content/
```

CI builds Linux and Windows artifacts on every push (`.github/workflows/ci.yml`).
Pushing a `v*` tag publishes a GitHub Release with tester archives; see
[RELEASING.md](RELEASING.md). Testers start with [docs/TESTERS.md](docs/TESTERS.md).
