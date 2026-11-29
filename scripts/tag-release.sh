#!/usr/bin/env bash
# Tag a release and push the tag, which starts the Release workflow.
# Run it on your own machine (cloud sessions can't push tags), after the
# chore/release-vX.Y.Z PR from scripts/prepare-release.sh has merged.
#   scripts/tag-release.sh            # latest vX.Y.Z tag + 0.0.1
#   scripts/tag-release.sh 0.2.0      # or v0.2.0
# It checks main is clean and up to date, the tag is new, and Cargo.toml and
# CHANGELOG.md match the version, then asks before tagging and pushing.
set -euo pipefail
cd "$(dirname "$0")/.."
die() { echo "error: $*" >&2; exit 1; }

branch="$(git rev-parse --abbrev-ref HEAD)"
[[ "$branch" == main ]] || die "on '$branch'; run 'git switch main' first"
[[ -z "$(git status --porcelain)" ]] || die "working tree is not clean; commit or stash first"
git fetch --quiet --tags origin main
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] ||
  die "main is not the same as origin/main; run 'git pull --ff-only' first"

if [[ $# -gt 0 ]]; then
  VERSION="${1#v}"
else
  latest="$(git tag --list 'v[0-9]*.[0-9]*.[0-9]*' --sort=-v:refname |
    grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | head -n1 || true)"
  [[ -n "$latest" ]] || die "no vX.Y.Z tag yet; pass the version, e.g. 0.1.0"
  IFS=. read -r major minor patch <<< "${latest#v}"
  VERSION="$major.$minor.$((patch + 1))"
  echo "Latest tag is $latest."
fi
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] ||
  die "'$VERSION' is not SemVer (e.g. 0.1.0 or 0.2.0-rc.1)"
TAG="v$VERSION"

git rev-parse -q --verify "refs/tags/$TAG" > /dev/null && die "tag $TAG already exists"
[[ -z "$(git ls-remote --tags origin "refs/tags/$TAG")" ]] || die "tag $TAG already exists on origin"

# The same checks as the workflow's verify job, so a bad tag never gets pushed.
cargo_version="$(awk '/^\[workspace.package\]/{p=1;next} /^\[/{p=0} p && /^version = /{gsub(/"/,"",$3); print $3; exit}' Cargo.toml)"
[[ "$cargo_version" == "$VERSION" ]] ||
  die "Cargo.toml is at $cargo_version, not $VERSION; merge 'scripts/prepare-release.sh $VERSION' first"
scripts/release-notes.sh "$VERSION" > /dev/null 2>&1 ||
  die "CHANGELOG.md has no entries under '## [$VERSION]'; merge 'scripts/prepare-release.sh $VERSION' first"

echo
echo "About to tag $(git log -1 --format='%h %s') as $TAG and push it to origin."
echo "That starts the Release workflow, which publishes the build to testers."
read -r -p "Push $TAG? [y/N] " answer
[[ "$answer" =~ ^[Yy]$ ]] || { echo "Nothing tagged."; exit 1; }

git tag -a "$TAG" -m "$TAG"
git push origin "$TAG"
echo "Pushed $TAG. Watch Actions → Release:"
echo "  https://github.com/Earlyflash/TheWeightOfOfficeGame/actions/workflows/release.yml"
