#!/usr/bin/env bash
set -euo pipefail

# Run fmt, clippy, and tests for Rust workspaces.
# This is the local mirror of the CI gate described in
# docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD.
#
# Usage:
#   ./scripts/check.sh [workspace-dir ...]   (default: all workspaces)
#
# Examples:
#   ./scripts/check.sh                       # check all workspaces
#   ./scripts/check.sh rust/tetris           # check just tetris
#   ./scripts/check.sh rust/microphone       # check just microphone
#
# The script exits on the first failure (set -e). To keep going
# after a failure, run individual workspace checks manually.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"

# Default workspaces: per-game workspaces + standalone workspaces
# (there is no shared rust/Cargo.toml anymore)
default_workspaces=(
  "$RUST_DIR/canasta"            # Canasta workspace
  "$RUST_DIR/checkers"           # Checkers workspace
  "$RUST_DIR/chess"              # Chess workspace
  "$RUST_DIR/chinese_checkers"   # Chinese Checkers workspace
  "$RUST_DIR/golf"               # Golf workspace
  "$RUST_DIR/klondike"           # Klondike workspace
  "$RUST_DIR/mancala"            # Mancala workspace
  "$RUST_DIR/math_quiz"          # Math Quiz workspace
  "$RUST_DIR/marbles"            # Marbles workspace
  "$RUST_DIR/racing"             # Racing workspace
  "$RUST_DIR/peggle"             # Peggle workspace
  "$RUST_DIR/pyramid"            # Pyramid workspace
  "$RUST_DIR/scrabble"           # Scrabble workspace
  "$RUST_DIR/tower_of_hanoi"     # Tower of Hanoi workspace
  "$RUST_DIR/wine_glasses"       # Wine Glasses workspace
  "$RUST_DIR/spider_solitaire"   # Spider Solitaire workspace
  "$RUST_DIR/tripeaks"           # TriPeaks workspace
  "$RUST_DIR/golf_kids"          # Golf Kids workspace
  "$RUST_DIR/tetris"             # Tetris workspace
  "$RUST_DIR/microphone"         # Microphone workspace
  "$RUST_DIR/othello"            # Othello workspace
  "$RUST_DIR/soundboard"         # Soundboard workspace
  "$RUST_DIR/openrouter_chat"    # OpenRouter chat workspace
)

# If arguments provided, use them; otherwise use defaults
if [[ $# -gt 0 ]]; then
  workspaces=("$@")
else
  workspaces=("${default_workspaces[@]}")
fi

check_workspace() {
  local workspace_dir="$1"
  local manifest="$workspace_dir/Cargo.toml"
  
  if [[ ! -f "$manifest" ]]; then
    echo "Skipping $workspace_dir (no Cargo.toml found)" >&2
    return 0
  fi
  
  local label="${workspace_dir#$ROOT_DIR/}"
  echo "=== Checking $label ==="
  
  cd "$workspace_dir"
  
  echo "--- cargo fmt --check ---"
  cargo fmt --all -- --check
  
  echo "--- cargo clippy ---"
  cargo clippy --all-targets -- -D warnings
  
  echo "--- cargo test ---"
  cargo test --workspace
  
  echo ""
}

for ws in "${workspaces[@]}"; do
  # Resolve relative paths to absolute
  if [[ "$ws" != /* ]]; then
    ws="$ROOT_DIR/$ws"
  fi
  check_workspace "$ws"
done

echo "All checks passed."
