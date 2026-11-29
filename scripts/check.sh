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
step "balance";  ./target/release/polsim balance --runs "${BALANCE_RUNS:-3000}" --check > /dev/null
echo -e "\n\033[32mall checks passed\033[0m"
