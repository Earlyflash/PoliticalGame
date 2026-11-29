#!/usr/bin/env bash
# One iteration of the loop: top up ideas, implement the oldest proposal.
source "$(dirname "$0")/common.sh"
cd "$ROOT"
MIN_IDEAS="${MIN_IDEAS:-3}"
count=$(find ideas/proposed -name '*.md' | wc -l)
if (( count < MIN_IDEAS )); then
  "$ROOT/scripts/auto/ideate.sh" $(( MIN_IDEAS - count ))
fi
next=$(ls -1tr ideas/proposed/*.md 2>/dev/null | head -n1)
[[ -n "$next" ]] || { echo "nothing to implement"; exit 0; }
"$ROOT/scripts/auto/implement.sh" "$next" "$@"
