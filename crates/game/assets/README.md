# Front-end art

Pixel art owned by the game itself (scenes, icons, UI sprites). Every PNG
under this folder is embedded into the binary at build time and loaded by
its path relative to here, e.g. `scenes/desk.png`. Minister portraits are
content and live in `content/portraits/` instead.

Rules for size, palette, naming and sprite sheets: `docs/ART.md`.

## Fonts

`fonts/` holds the two bundled fonts, embedded with `include_bytes!` in
`src/style.rs`, each with its SIL Open Font License beside it:

- `Silkscreen-Regular.ttf`: the pixel display font (titles, headings,
  buttons, tabs, nameplates). Use sizes on its 8px grid.
- `AtkinsonHyperlegible-Regular.ttf`: the body font (dilemmas, reports,
  speech bubbles).

Text picks a size from `style::Type` rather than an ad-hoc number.
