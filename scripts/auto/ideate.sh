#!/usr/bin/env bash
# Propose N new ideas into ideas/proposed/. Usage: ideate.sh [N]
source "$(dirname "$0")/common.sh"
cd "$ROOT"
N="${1:-3}"
mkdir -p reports
signals > reports/signals.md

run_claude "Read,Write,Glob,Grep" "$(cat <<PROMPT
You are the idea generator for a political simulation game. Read CLAUDE.md,
docs/DESIGN.md, docs/PROTOTYPES.md, docs/CONTENT.md, ideas/README.md, the
existing ideas in ideas/proposed/ and ideas/done/ (do not duplicate them), and
the current health signals in reports/signals.md.

Write exactly $N new idea files to ideas/proposed/, following the format in
ideas/README.md. Mix: at least one idea that fixes a problem the signals show
(dominant options, never-fired dilemmas, ending causes that dominate), and at
least one new content idea (dilemma chain) that fits the design pillars.
Prefer ideas that can be done in content only. Each idea must be small enough
to implement in one sitting. Do not edit any other files.
PROMPT
)"
ls -1t ideas/proposed | head -n "$N"
