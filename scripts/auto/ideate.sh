#!/usr/bin/env bash
# Propose N new ideas as GitHub issues of type Idea. Usage: ideate.sh [N]
# Needs an authenticated `gh`.
source "$(dirname "$0")/common.sh"
cd "$ROOT"
N="${1:-3}"
mkdir -p reports
signals > reports/signals.md
REPO="$(gh repo view --json nameWithOwner --jq .nameWithOwner)"
gh api --paginate "repos/$REPO/issues?state=all&type=Idea&per_page=100" \
  --jq '.[] | select(.pull_request | not) | "#\(.number) [\(.state)] \(.title)"' > reports/ideas.txt
DRAFTS="$(mktemp -d)"

run_claude "Read,Write,Glob,Grep" "$(cat <<PROMPT
You are the idea generator for a political simulation game. Read CLAUDE.md,
docs/DESIGN.md, docs/DESIGN_PILLAR.md, docs/PROTOTYPES.md, docs/CONTENT.md,
ideas/README.md, the existing ideas listed in reports/ideas.txt (do not
duplicate them; older, implemented ideas are also in ideas/done/), and the
current health signals in reports/signals.md.

Write exactly $N new idea drafts into $DRAFTS/, one Markdown file each,
following the issue format in ideas/README.md: front matter with title,
priority (Urgent/High/Medium/Low), effort (Low/Medium/High), area,
overnight_safe (Yes/No) and optional depends_on issue numbers, then
Why / What / Files / Done when. Mix: at least one idea that fixes a problem the signals
show (dominant options, never-fired dilemmas, ending causes that dominate),
and at least one new content idea (dilemma chain) that fits the design
pillars. Prefer ideas that can be done in content only. Each idea must be
small enough to implement in one sitting. Do not edit any other files.
PROMPT
)"

for f in "$DRAFTS"/*.md; do
  [[ -f "$f" ]] || continue
  python3 - "$f" > "$f.body" <<'PY'
import re, sys
t = open(sys.argv[1]).read()
m = re.match(r'---\n(.*?)\n---\n', t, re.S)
fm = dict((k.strip(), v.strip()) for k, _, v in (l.partition(':') for l in m.group(1).splitlines()))
deps = re.findall(r'\d+', fm.get('depends_on', ''))
out = (f"Depends on: {', '.join('#' + d for d in deps)}\n\n" if deps else "") + t[m.end():].strip()
print(out)
open(sys.argv[1] + '.meta', 'w').write(f"{fm['title']}\n" + ", ".join(
    f"{k}={fm.get(k, '?')}" for k in ("priority", "effort", "area", "overnight_safe")) + "\n")
PY
  title="$(sed -n 1p "$f.meta")"
  url="$(gh api "repos/$REPO/issues" -f title="$title" -F body=@"$f.body" -f type=Idea --jq .html_url)"
  # Issue fields aren't settable from here yet: set them in the sidebar.
  echo "$url  -> set fields: $(sed -n 2p "$f.meta")"
done
rm -rf "$DRAFTS"
