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
#   ./scripts/check.sh rust/checkers         # check just checkers
#   ./scripts/check.sh rust/script-tools     # check just script-tools
#
# The script exits on the first failure (set -e). To keep going
# after a failure, run individual workspace checks manually.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"

# Default workspaces: every Cargo workspace root under rust/ (there is
# no shared rust/Cargo.toml anymore). Retired prototypes live under
# archive/rust/ and are not checked.
default_workspaces=(
  "$RUST_DIR/checkers"              # Checkers workspace (core + network)
  "$RUST_DIR/chess"                 # Chess workspace (core)
  "$RUST_DIR/klondike"              # Klondike workspace (core)
  "$RUST_DIR/spider_solitaire"      # Spider Solitaire workspace (core)
  "$RUST_DIR/secure_password_store" # Secure password store workspace (core)
  "$RUST_DIR/chat_firebase"         # Firebase chat client
  "$RUST_DIR/webrtc_firebase"       # WebRTC signalling over Firestore
  "$RUST_DIR/p2p_transport"         # Shared p2p transport
  "$RUST_DIR/script-tools"          # Repo scripting helpers
  "$RUST_DIR/checkers/checkers_godot"   # Checkers GDExtension
  "$RUST_DIR/chess/chess_godot"         # Chess GDExtension
  "$RUST_DIR/klondike/klondike_godot"   # Klondike GDExtension
  "$RUST_DIR/spider_godot"              # Spider GDExtension
  "$RUST_DIR/firebase/auth_godot"       # Firebase Auth GDExtension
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
