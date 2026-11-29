#!/usr/bin/env bash
# Idempotent setup for a fresh Linux cloud/CI environment (e.g. a Claude Code
# cloud session). Paste into the environment's setup script, or run once.
set -euo pipefail
if ! command -v cargo >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi
rustup component add rustfmt clippy
SUDO=""; [[ $(id -u) -ne 0 ]] && SUDO="sudo"
if command -v apt-get >/dev/null; then
  $SUDO apt-get update -qq
  # GUI build deps + a virtual display / software renderer for --screenshot.
  $SUDO apt-get install -y -qq libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev \
    libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev \
    xvfb mesa-vulkan-drivers libvulkan1 >/dev/null
fi
cargo build --workspace
# Ideas are GitHub issues (ideas/README.md). scripts/auto/* need a logged-in
# GitHub CLI; cloud agents without one use the GitHub MCP tools instead.
if command -v gh >/dev/null && gh auth status >/dev/null 2>&1; then
  echo "gh: logged in; scripts/auto/next-idea.sh --all prints the idea queue"
else
  echo "gh: not logged in; read idea issues with the GitHub MCP tools (label: idea)"
fi
echo "ready: run ./scripts/check.sh"
