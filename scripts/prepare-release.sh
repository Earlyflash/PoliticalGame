#!/usr/bin/env bash
# Prepare a release commit: move CHANGELOG.md "Unreleased" entries under the
# new version and today's date, start a fresh empty Unreleased section, and set
# the workspace version in Cargo.toml / Cargo.lock.
#   scripts/prepare-release.sh 0.1.0
# It only edits files; commit, PR and tag by hand (see RELEASING.md).
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="${1:?usage: prepare-release.sh <version>}"
VERSION="${VERSION#v}"
if ! [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
  echo "error: '$VERSION' is not SemVer (e.g. 0.1.0 or 0.2.0-rc.1)" >&2; exit 1
fi
if grep -q "^## \[$VERSION\]" CHANGELOG.md; then
  echo "error: CHANGELOG.md already has a section for $VERSION" >&2; exit 1
fi
if ! grep -q '^## \[Unreleased\]' CHANGELOG.md; then
  echo "error: CHANGELOG.md has no '## [Unreleased]' section" >&2; exit 1
fi
DATE="$(date -u +%Y-%m-%d)"
tmp="$(mktemp)"
awk -v v="$VERSION" -v d="$DATE" '
  !done && /^## \[Unreleased\]/ { print; print ""; print "## [" v "] - " d; done = 1; next }
  { print }
' CHANGELOG.md > "$tmp"
mv "$tmp" CHANGELOG.md
# Workspace version (the first `version = ` under [workspace.package]).
awk -v v="$VERSION" '
  /^\[workspace.package\]/ { inpkg = 1 }
  /^\[/ && !/^\[workspace.package\]/ { inpkg = 0 }
  inpkg && !set && /^version = / { print "version = \"" v "\""; set = 1; next }
  { print }
' Cargo.toml > "$tmp"
mv "$tmp" Cargo.toml
cargo update --workspace --quiet
scripts/release-notes.sh "$VERSION" > /dev/null
echo "Prepared $VERSION ($DATE). Review 'git diff', then commit as:"
echo "  chore: release v$VERSION"
