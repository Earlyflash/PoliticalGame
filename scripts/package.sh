#!/usr/bin/env bash
# Build a release folder suitable for a Steam depot: dist/<os>/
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
echo "packaged → $OUT"
