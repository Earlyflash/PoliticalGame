#!/usr/bin/env bash
# One iteration of the loop: top up ideas, implement the next eligible idea
# issue (highest priority, unblocked, not in an open PR; see next-idea.sh).
source "$(dirname "$0")/common.sh"
cd "$ROOT"
MIN_IDEAS="${MIN_IDEAS:-3}"
count=$(gh issue list --label idea --state open --limit 500 --json number --jq length)
if (( count < MIN_IDEAS )); then
  "$ROOT/scripts/auto/ideate.sh" $(( MIN_IDEAS - count ))
fi
next="$("$ROOT/scripts/auto/next-idea.sh")"
[[ -n "$next" ]] || { echo "nothing to implement"; exit 0; }
"$ROOT/scripts/auto/implement.sh" "$next" "$@"
