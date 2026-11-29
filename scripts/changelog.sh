#!/usr/bin/env bash
# Compile changelog fragments (changes/*.md) into one Keep a Changelog body,
# grouped by section, and print it. Exits 1 if a fragment is malformed.
#   scripts/changelog.sh            # preview the next release's notes
#   scripts/changelog.sh FILE...    # compile these files instead
# Each PR adds its own fragment, so parallel PRs never edit the same lines of
# CHANGELOG.md. scripts/prepare-release.sh folds them in. Format:
# changes/README.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# -gt 0 ]]; then
  files=("$@")
else
  shopt -s nullglob
  files=()
  for f in changes/*.md; do
    [[ "$(basename "$f")" == README.md ]] || files+=("$f")
  done
fi
[[ ${#files[@]} -gt 0 ]] || exit 0
awk '
  BEGIN {
    n = split("Added Changed Deprecated Removed Fixed Security", order, " ")
    for (i = 1; i <= n; i++) known[order[i]] = 1
  }
  FNR == 1 { flush(); sec = "" }
  /^### / {
    flush()
    sec = substr($0, 5); sub(/[ \t]+$/, "", sec)
    if (!(sec in known)) {
      printf "%s:%d: unknown section \"### %s\" (use one of: Added Changed Deprecated Removed Fixed Security)\n", FILENAME, FNR, sec > "/dev/stderr"
      bad = 1
    }
    next
  }
  /^#/ {
    printf "%s:%d: only \"### <Section>\" headings are allowed in a fragment\n", FILENAME, FNR > "/dev/stderr"
    bad = 1; next
  }
  {
    if (sec == "") {
      if ($0 ~ /[^ \t]/) {
        printf "%s:%d: text before the first \"### <Section>\" heading\n", FILENAME, FNR > "/dev/stderr"
        bad = 1
      }
      next
    }
    chunk = chunk $0 "\n"
  }
  END {
    flush()
    if (bad) exit 1
    first = 1
    for (i = 1; i <= n; i++) {
      s = order[i]
      if (body[s] == "") continue
      if (!first) printf "\n"
      printf "### %s\n\n%s", s, body[s]
      first = 0
    }
  }
  # Append the current chunk, trimmed of blank lines at both ends, to its section.
  function flush() {
    if (sec != "" && (sec in known)) {
      sub(/^([ \t]*\n)+/, "", chunk)
      sub(/(\n[ \t]*)+$/, "", chunk)
      if (chunk != "") body[sec] = body[sec] chunk "\n"
    }
    chunk = ""
  }
' "${files[@]}"
