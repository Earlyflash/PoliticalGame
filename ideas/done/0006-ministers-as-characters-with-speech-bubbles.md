---
title: Show ministers as pixel-art characters who speak in speech bubbles
kind: ui
size: M
source: human
---

## Why
Paul: "we need pixel graphics" and "I want the ministers and advisers to
appear as individuals with the text they say as speech bubbles."

Today every minister is a line of text. In `dilemma_card`
(`crates/game/src/main.rs`) advice renders as
`✔ Ines Moravec (Finance): "…"`, and the briefing is a grey italic
"Briefing from …" caption. Prototype B asks "do personalities make choices
more memorable than numbers?", and a face plus a voice is the cheapest way to
find out. The eight ministers in `content/world.toml` (Moravec, Brand,
Halloran, Castell, Lind, Wilk, Vos, Fenn) already have names, departments,
factions and resignation lines. They just have no faces.

**Art direction.** Pixel art: small, readable character busts with a
limited palette, in the spirit of political and management sims drawn in
pixels. Each minister should be recognisable at a glance from silhouette and
colour, e.g. Lind's white coat, Brand's uniform collar, Wilk's flat cap. All
art is original and fictional. No real politicians' likenesses (CLAUDE.md
rule 5).

## What
This idea is the first slice: portraits and speech bubbles in the existing
egui front-end. It needs no `crates/sim` changes.

1. **Portrait files by convention, not schema.** The game loads
   `content/portraits/<advisor id>.png` (e.g. `finance.png`,
   `chief_of_staff.png`). Native size is 32×32, transparent background. If a
   file is missing, the game draws a placeholder: a coloured block with
   initials, coloured from a hash of the id. So the UI work can land before
   any art exists. Decode with the `png` crate the game already depends on
   and cache one `egui::TextureHandle` per advisor. No new dependencies.
2. **Crisp scaling.** Load textures with `egui::TextureOptions::NEAREST` and
   draw only at whole-number multiples (2× = 64 px in advice rows, 3× = 96 px
   for the briefing minister), so pixels never blur. Use the window's
   `pixels_per_point` when picking the multiple.
3. **Speech bubbles for advice.** Each `game.advice(option)` entry becomes a
   row: portrait with name and role underneath, then a bubble with a tail
   pointing at the portrait. Draw the bubble with `ui.painter()` as square
   corners and a 2 px border so it matches the pixel look. A 9-slice bubble
   PNG can replace it later. The border colour shows the stance (GOOD green
   for, BAD red against), so the ✔/✘ is no longer the only cue. Ministers
   against sit on one side, ministers for on the other. Text stays a normal
   readable font, not a pixel font, for now.
4. **Briefing minister.** When a dilemma has an `advisor`, show their
   portrait at 3× beside the title, with the first briefing paragraph as
   their speech bubble.
5. **Later (follow-up ideas, not this slice).** Expression variants are cheap
   in pixel art (`finance_angry.png`, `finance_pleased.png`), chosen from a
   minister's confidence meter. Add a greyed or "empty chair" portrait after
   a resignation, a 2-frame idle blink, a player-leader portrait chosen on
   the title screen, and a pixel UI font.

### Asset pipeline
- Draw in Aseprite (paid, files are ours), or free LibreSprite or Pixelorama.
  Keep the source `.aseprite` or `.pxo` files in `art/portraits/` and export
  PNGs to `content/portraits/`.
- Use one shared palette (e.g. 32 colours, kept in `art/palette.png`) so
  ministers look like one cast.
- Pixel art keeps the runtime simple: 2D textures in egui, no 3D, and
  negligible cost on Steam Deck. Modders can swap PNGs.

### Sourcing and licensing
- **Commissioned pixel artist (recommended for ship).** Work-for-hire with a
  full copyright assignment, including commercial and Steam use. About 8
  busts, plus expressions later.
- **Asset packs (e.g. itch.io).** Fine for placeholders. Check each licence
  allows commercial use and redistribution in a moddable `content/` folder;
  CC0 is safest.
- **AI-generated images.** Usually needs heavy cleanup to be true pixel art.
  Steam's content survey requires disclosure, and copyright over pure AI
  output is uncertain, so don't ship it as final art without deciding that
  first.
- Record provenance and licence per file in `content/portraits/CREDITS.md`.

### Determinism and check.sh
- Art is view-only. `crates/sim` is untouched, so determinism, `polsim
  validate`, the decision tree and `balance` are unaffected. Before/after
  `polsim balance --json` should be identical.
- Optional: `polsim validate` warns (not errors) when an advisor has no
  portrait. That touches `crates/sim` validation, so add it with a test, or
  leave it out.
- Repo size: 32×32 PNGs are a few hundred bytes each, so no Git LFS needed.
- `scripts/package.sh` must ship `content/portraits/` (it already ships
  `content/`).

## Done when
- With no portrait files, every minister in the briefing and the advice
  shows a placeholder and a speech bubble. Screenshot via
  `xvfb-run -a cargo run -p game -- --seed 3 --autoplay 2 --estimates --screenshot <png>`,
  attached to the PR.
- Dropping a 32×32 PNG at `content/portraits/finance.png` replaces Moravec's
  placeholder with no code change, and it renders crisp, not blurred.
- Readable at 1280×800 (Steam Deck); bubbles wrap and don't overflow.
- `polsim balance --json` before and after is identical; `scripts/check.sh`
  passes.
- Follow-up ideas filed: commission or source the 8 original portraits;
  expressions and resigned state; leader portrait.

## Outcome
Built in `crates/game` only; `crates/sim` and all TOML are untouched.

- **Placeholder art.** `scripts/gen-placeholder-portraits.py` (standard
  library only) draws the eight ministers as 32×32 pixel busts in one shared
  palette, each with a visual cue from their brief: Moravec's pearls and
  glasses, Brand's uniform and epaulettes, Halloran's red cardigan and union
  badge, Castell's bun and scarf, Lind's white coat and stethoscope, Wilk's
  flat cap and beard, Vos's court bands, Fenn's loosened tie. They live in
  `content/portraits/`, with provenance in `CREDITS.md`. We went with 32×32
  rather than 48×48 so a 2× portrait (64 px) matches the height of a
  one-line bubble and the dilemma card doesn't grow too tall.
- **Speech bubbles.** The briefing minister speaks at 3× (96 px) in a gold
  bubble. Each piece of advice is a 2× portrait plus a square-cornered
  bubble with a tail, green and on the left for support, red and on the
  right against. Portraits snap to the physical pixel grid and use
  `TextureOptions::NEAREST`.
- **Cabinet report.** Ministers who felt heard or overruled show a 1× face;
  a resigned minister's face is greyed.
- **Fallback.** A missing PNG becomes a coloured tile with initials, with
  the colour taken from an FNV hash of the id (checked by deleting
  `finance.png`).
- **Tests.** `cargo test -p game` checks that every advisor has a 32×32
  portrait, that no PNG is orphaned, and how initials are formed.
- **Also fixed.** `scripts/cloud-setup.sh` now installs
  `libxkbcommon-x11-0`, without which `--screenshot` panicked under xvfb.
- **Balance.** `polsim balance --json --policies greedy` output is
  byte-identical before and after.

Follow-ups for new ideas: commission or source final art; expressions
driven by confidence; an idle blink; a leader portrait; a pixel UI font.
