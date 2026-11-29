#!/usr/bin/env bash
# Build a release folder suitable for a Steam depot or a tester archive:
# dist/<os>/ holding the binary, content/ and a tester README.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release -p game
case "$(uname -s)" in
  Linux*)  OS=linux;   EXE=leader ;;
  MINGW*|MSYS*|CYGWIN*) OS=windows; EXE=leader.exe ;;
  *) OS="$(uname -s | tr A-Z a-z)"; EXE=leader ;;
esac
OUT="dist/$OS"
rm -rf "$OUT" && mkdir -p "$OUT"
cp "target/release/$EXE" "$OUT/"
cp -r content "$OUT/content"
cp docs/TESTERS.md "$OUT/README.md"
cp CHANGELOG.md "$OUT/CHANGELOG.md"
echo "packaged → $OUT"
