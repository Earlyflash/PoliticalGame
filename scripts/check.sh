#!/usr/bin/env bash
# The single quality gate. Humans, CI and automation agents all run this.
# Exit 0 = safe to merge.
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n\033[1m==> %s\033[0m\n' "$*"; }

step "format";   cargo fmt --all -- --check
step "lint";     cargo clippy --workspace --all-targets -- -D warnings
step "test";     cargo test --workspace --quiet
step "build polsim"; cargo build --release -p polsim --quiet
step "validate content"; ./target/release/polsim validate
step "decision tree doc is current"
./target/release/polsim graph > /tmp/decision-tree.$$.md
if ! diff -q <(sed -n '/^```mermaid/,$p' docs/DECISION_TREE.md) /tmp/decision-tree.$$.md >/dev/null; then
  echo "docs/DECISION_TREE.md is stale: run scripts/gen-docs.sh"; rm -f /tmp/decision-tree.$$.md; exit 1
fi
rm -f /tmp/decision-tree.$$.md
step "balance";  ./target/release/polsim balance --runs "${BALANCE_RUNS:-3000}" --check > /dev/null
echo -e "\n\033[32mall checks passed\033[0m"
