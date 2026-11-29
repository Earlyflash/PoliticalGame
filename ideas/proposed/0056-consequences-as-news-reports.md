---
title: Show consequences as news reports
kind: ui
size: S
source: playtest
priority: P1
---

## Why
After a choice, the consequences are a list of "Meter +3: reason" lines.
Paul wants them as a newspaper article or TV news report, so they read as
events in the world rather than a stats readout.

## What
- The report card becomes a front page or a TV bulletin: headline from
  the option's `outcome`, a standfirst, and the effects as short
  "paragraphs" built from each `why`.
- Delayed consequences ("because of …") arrive as follow-up stories.
- Exact deltas stay in a small "the numbers" box (hidden when 0022's hidden
  stats are on).

## Files
`crates/game` report widget. **Overlaps 0048** (morning papers): share the
newspaper layout and fictional mastheads, and 0020 (breaking news art).
