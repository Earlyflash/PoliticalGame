---
title: An options screen for video, audio and gameplay settings
kind: ui
size: S
source: human
priority: P1
---

## Why
Players expect to set resolution, window mode and volume before they play,
and Steam Deck needs it. Several ideas each want a setting of their own
(text size in 0018, "no timers" in 0020, voice in 0021, hidden stats in
0022, the guide in 0030), so they need one place to live.

## What
- **Video:** window mode (windowed / borderless / fullscreen), resolution
  for windowed mode, vsync, UI scale.
- **Audio:** master, music, effects and voice volume, with mute. Sliders
  can exist before there is audio; wire them up when 0021 lands.
- **Gameplay:** advisor estimates on/off (the existing toggle), plus a
  section ready for hidden stats, timers and the guide.
- Settings saved to a small file in the platform config folder (next to
  the save from 0014) and applied at launch. Not part of `crates/sim`.
- Reachable from the main menu (0031) and the in-game pause menu.

## Files
New `crates/game/src/screens/options.rs`, a `settings.rs`, and small hooks
in `main.rs`. **Overlaps 0018:** text size and the pause menu belong here,
so build 0032 first and have 0018 add only keyboard play, or merge the two.
Pairs with 0031.

## Done when
- Changing window mode, UI scale and volume takes effect and survives a
  restart.
- Screenshot of the options screen.
- `scripts/check.sh` passes.
