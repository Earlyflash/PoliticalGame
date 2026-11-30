### Changed

- Minister portraits and the title scene now stay crisp at any UI scale or
  hi-DPI setting (150%, 200% and so on), instead of only at whole-number
  display scales.
- The game's art is built into the program, so a portrait missing from the
  `content/` folder no longer falls back to initials. Dropping a PNG into
  `content/portraits/` still replaces one.

### Fixed

- The game no longer crashes when the window is very narrow at a large UI
  scale.
