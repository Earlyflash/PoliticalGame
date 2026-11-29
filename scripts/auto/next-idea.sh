#!/usr/bin/env bash
# Print the number of the idea issue to build next, or nothing if none is
# eligible. Needs an authenticated `gh`. Usage: next-idea.sh [--all]
# (--all prints every eligible issue in order, with its title).
#
# Rule (the same one the scheduled builds follow, see docs/AUTOMATION.md):
# open issues labelled `idea`, not `parked` or `in-progress`; every issue on their
# "Depends on: #a, #b" line is closed; no open PR says "Closes #N" or links
# the issue. Highest priority label wins (P0 > P1 > P2 > P3 > none), then
# the lowest issue number.
set -euo pipefail
cd "$(dirname "$0")/../.."
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
gh issue list --label idea --state open --limit 500 --json number,title,labels,body >"$tmp/issues.json"
gh issue list --state closed --limit 1000 --json number >"$tmp/closed.json"
gh pr list --state open --limit 200 --json number,body,closingIssuesReferences >"$tmp/prs.json"
python3 - "$tmp" "$@" <<'PY'
import json, re, sys
d = sys.argv[1]
load = lambda f: json.load(open(f"{d}/{f}.json"))
issues, prs = load("issues"), load("prs")
closed = {i["number"] for i in load("closed")}
taken = set()
for p in prs:
    taken |= {r["number"] for r in p.get("closingIssuesReferences") or []}
    taken |= {int(n) for n in re.findall(r'(?i)\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?|implements?)\s+#(\d+)', p.get("body") or "")}
def prio(i):
    names = {l["name"] for l in i["labels"]}
    return next((k for k in range(4) if f"P{k}" in names), 4)
ok = []
for i in issues:
    names = {l["name"] for l in i["labels"]}
    if names & {"parked", "in-progress"} or i["number"] in taken:
        continue
    m = re.search(r'(?im)^depends on:(.*)$', i["body"] or "")
    deps = {int(n) for n in re.findall(r'#(\d+)', m.group(1))} if m else set()
    if deps - closed:
        continue
    ok.append(i)
ok.sort(key=lambda i: (prio(i), i["number"]))
if "--all" in sys.argv[2:]:
    for i in ok:
        print(f'#{i["number"]}\t{"P%d" % prio(i) if prio(i) < 4 else "-"}\t{i["title"]}')
elif ok:
    print(ok[0]["number"])
PY
