#!/usr/bin/env bash
# Implement one idea on a fresh branch in a worktree and open a PR.
# Usage: implement.sh ideas/proposed/<idea>.md   [--no-pr]
source "$(dirname "$0")/common.sh"
cd "$ROOT"
IDEA="${1:?usage: implement.sh ideas/proposed/<idea>.md [--no-pr]}"
NO_PR="${2:-}"
[[ -f "$IDEA" ]] || { echo "no such idea: $IDEA" >&2; exit 2; }
SLUG="$(basename "$IDEA" .md)"
# Branches are named after the feature: feat/<idea-slug> (repo convention).
BRANCH="feat/${SLUG#[0-9][0-9][0-9][0-9]-}"
WT="$ROOT/.worktrees/$SLUG"

git fetch -q origin main 2>/dev/null || true
BASE="$(git rev-parse --verify -q origin/main || git rev-parse main)"
git worktree add -q -b "$BRANCH" "$WT" "$BASE"
cd "$WT"
# New ideas are untracked on main; carry the idea into the branch so the PR
# records it (it ends up in ideas/done/).
if [[ ! -f "$IDEA" ]]; then
  mkdir -p "$(dirname "$IDEA")" && cp "$ROOT/$IDEA" "$IDEA" && git add "$IDEA"
fi

cargo build --release -q -p polsim
./target/release/polsim balance --runs 2000 --json > /tmp/before-$SLUG.json || true

run_claude "Read,Edit,Write,Glob,Grep,Bash(cargo:*),Bash(./scripts/check.sh:*),Bash(./target/release/polsim:*),Bash(git mv:*),Bash(git status:*),Bash(git diff:*)" "$(cat <<PROMPT
Implement this idea for the game in this repository. Follow CLAUDE.md
strictly (content over code, never loosen balance.toml, fictional setting).

--- idea: $IDEA ---
$(cat "$ROOT/$IDEA")
--- end idea ---

When done: \`git mv $IDEA ideas/done/\` and append a short "## Outcome"
section to it describing what you changed and the before/after balance
numbers. If players would notice the change, describe it in a new file
\`changes/${SLUG#[0-9][0-9][0-9][0-9]-}.md\` (format: changes/README.md); never
edit CHANGELOG.md. Don't edit balance.toml or docs/DECISION_TREE.md: both
are updated at release, and PRs that touch them conflict with each other.
Iterate until ./scripts/check.sh passes. Do not commit.
PROMPT
)"

if ! ./scripts/check.sh; then
  echo "checks failed; leaving worktree for inspection: $WT" >&2
  exit 1
fi

# The "after" numbers double as this idea's entry in the balance history,
# recorded only after a green check (check.sh itself never writes it, so
# local runs don't dirty the tree). One file per idea, so parallel PRs never
# conflict on it. `commit` is the base the branch started from.
./target/release/polsim balance --runs 2000 --json \
  --history "reports/history/${SLUG}.jsonl" \
  --commit "$(git rev-parse --short=9 "$BASE")" --label "$SLUG" \
  --date "$(date -u +%F)" > /tmp/after-$SLUG.json
# Shared files are updated at release; keeping them out of the PR is what
# stops parallel PRs conflicting.
git checkout -q -- docs/DECISION_TREE.md CHANGELOG.md 2>/dev/null || true
git add -A
git commit -q -m "feat: implement idea ${SLUG}

Implemented by the automation loop from ${IDEA}.

Co-Authored-By: Claude <noreply@anthropic.com>"

if [[ "$NO_PR" == "--no-pr" ]]; then
  echo "committed on $BRANCH in $WT (no PR)"; exit 0
fi
git push -q -u origin "$BRANCH"
summary() { python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(" | ".join(f"{k}: win {v["win_rate"]:.0%}, dominant {len(v["dominant_options"])}" for k,v in d.items()))' "$1" 2>/dev/null || echo n/a; }
gh pr create --base main --head "$BRANCH" --title "feat: implement idea ${SLUG}" --body "$(cat <<BODY
Automated implementation of \`${IDEA}\`.

**Balance before:** $(summary /tmp/before-$SLUG.json)
**Balance after:**  $(summary /tmp/after-$SLUG.json)

All gates in \`scripts/check.sh\` passed locally.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
BODY
)"
# The idea now lives in the PR; drop the untracked local copy.
git -C "$ROOT" ls-files --error-unmatch "$IDEA" >/dev/null 2>&1 || rm -f "$ROOT/$IDEA"
