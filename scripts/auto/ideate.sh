#!/usr/bin/env bash
# Propose N new ideas as GitHub issues (label `idea`). Usage: ideate.sh [N]
# Needs an authenticated `gh`.
source "$(dirname "$0")/common.sh"
cd "$ROOT"
N="${1:-3}"
mkdir -p reports
signals > reports/signals.md
gh issue list --label idea --state all --limit 500 --json number,title,state \
  --jq '.[] | "#\(.number) [\(.state)] \(.title)"' > reports/ideas.txt
DRAFTS="$(mktemp -d)"

run_claude "Read,Write,Glob,Grep" "$(cat <<PROMPT
You are the idea generator for a political simulation game. Read CLAUDE.md,
docs/DESIGN.md, docs/DESIGN_PILLAR.md, docs/PROTOTYPES.md, docs/CONTENT.md,
ideas/README.md, the existing ideas listed in reports/ideas.txt (do not
duplicate them; older, implemented ideas are also in ideas/done/), and the
current health signals in reports/signals.md.

Write exactly $N new idea drafts into $DRAFTS/, one Markdown file each,
following the issue format in ideas/README.md (front matter with title,
priority, area and optional depends_on issue numbers, then Why / What /
Files / Done when). Mix: at least one idea that fixes a problem the signals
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
open(sys.argv[1] + '.meta', 'w').write(f"{fm['title']}\n{fm.get('priority', 'P2')},{fm.get('area', 'sim')}\n")
PY
  title="$(sed -n 1p "$f.meta")"; labels="idea,$(sed -n 2p "$f.meta")"
  gh issue create --title "$title" --label "$labels" --body-file "$f.body"
done
rm -rf "$DRAFTS"
