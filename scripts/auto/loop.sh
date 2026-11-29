#!/usr/bin/env bash
# One iteration of the loop: top up ideas, implement the next eligible idea
# Idea issue (highest Priority, unblocked, unclaimed, Overnight-Safe; see
# next-idea.sh).
source "$(dirname "$0")/common.sh"
cd "$ROOT"
MIN_IDEAS="${MIN_IDEAS:-3}"
REPO="$(gh repo view --json nameWithOwner --jq .nameWithOwner)"
count=$(gh api --paginate "repos/$REPO/issues?state=open&type=Idea&per_page=100" --jq '.[] | select(.pull_request | not) | .number' | wc -l)
if (( count < MIN_IDEAS )); then
  "$ROOT/scripts/auto/ideate.sh" $(( MIN_IDEAS - count ))
fi
next="$("$ROOT/scripts/auto/next-idea.sh" --overnight)"
[[ -n "$next" ]] || { echo "nothing to implement"; exit 0; }
"$ROOT/scripts/auto/implement.sh" "$next" "$@"
