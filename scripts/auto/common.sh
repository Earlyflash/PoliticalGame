# Shared helpers for the automation loop. Sourced, not executed.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CLAUDE_BIN="${CLAUDE_BIN:-claude}"
CLAUDE_MODEL="${CLAUDE_MODEL:-}"   # empty = CLI default

run_claude() {  # run_claude <allowed-tools> <prompt>
  local tools="$1" prompt="$2"
  local args=(-p "$prompt" --permission-mode acceptEdits --allowedTools "$tools")
  [[ -n "$CLAUDE_MODEL" ]] && args+=(--model "$CLAUDE_MODEL")
  "$CLAUDE_BIN" "${args[@]}"
}

signals() {  # writes current game-health signals to stdout
  cargo build --release -q -p polsim
  echo "## Content inventory"; ./target/release/polsim list
  echo; echo "## Validator"; ./target/release/polsim validate || true
  echo; echo "## Balance (1500 runs per policy)"
  ./target/release/polsim balance --runs 1500 --check 2>&1 | grep -vE '^\s+[a-z_]+\s+[0-9.]+$' || true
  echo; echo "## Balance history (trend across merged ideas)"
  ./target/release/polsim history --last 15 || true
}
