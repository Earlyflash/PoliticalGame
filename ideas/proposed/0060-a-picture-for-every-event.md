---
title: A picture for every event
kind: ui
size: M
source: playtest
priority: P2
depends_on: [0051]
---

## Why
Each dilemma is text only. Paul wants a striking graphic with each new
event.

## What
- An optional `image` per dilemma in content, shown at the top of the card;
  a fallback per tag (strike, flood, border, scandal) so every dilemma has
  something.
- Pixel-art style per 0051; start with the tag fallbacks (≈10 images),
  then add per-dilemma art.
- Validator: referenced images exist.

## Files
`crates/sim` (schema + validator), `content/`, `crates/game/assets/`,
dilemma widget. **Depends on 0051**; overlaps 0045 (the folder on the desk).
