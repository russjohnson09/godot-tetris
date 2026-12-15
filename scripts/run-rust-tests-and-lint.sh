#!/usr/bin/env bash
set -euo pipefail

# Run Rust tests and clippy lint for all projects under rust/.
#
# Covers:
# - the shared ggez workspace at rust/Cargo.toml (members listed there)
# - each standalone project excluded from that workspace (see the
#   `exclude` list in rust/Cargo.toml) plus rust/sqlite_chat, which
#   declares its own [workspace] table.
#
# Usage:
#   ./scripts/run-rust-tests-and-lint.sh
#
# The script exits on the first failure (set -e). To keep going
# after a failure, run with `bash -x` or relax `set -e` manually.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"

run_for_manifest() {
  local manifest="$1"
  local label="$2"
  echo "=== $label ==="
  echo "Manifest: $manifest"
  echo "--- cargo test ---"
  cargo test --manifest-path "$manifest" --workspace
  echo "--- cargo clippy ---"
  cargo clippy --manifest-path "$manifest" --workspace -- -D warnings
  echo ""
}

# Main shared workspace (rust/Cargo.toml)
run_for_manifest "$RUST_DIR/Cargo.toml" "rust workspace (rust/Cargo.toml)"

# Standalone projects (kept in sync with the `exclude` list in
# rust/Cargo.toml, plus sqlite_chat which has its own workspace).
standalone_manifests=(
  "$RUST_DIR/chat_firebase/Cargo.toml"
  "$RUST_DIR/checkers/checkers_godot/Cargo.toml"
  "$RUST_DIR/crt_warp_shader/Cargo.toml"
  "$RUST_DIR/example_godot_extension/Cargo.toml"
  "$RUST_DIR/gba_rust/Cargo.toml"
  "$RUST_DIR/golf_kids/Cargo.toml"
  "$RUST_DIR/loss/Cargo.toml"
  "$RUST_DIR/microphone/Cargo.toml"
  "$RUST_DIR/openrouter_chat/Cargo.toml"
  "$RUST_DIR/othello/Cargo.toml"
  "$RUST_DIR/p2p_chat/Cargo.toml"
  "$RUST_DIR/script-tools/Cargo.toml"
  "$RUST_DIR/secure_password_store/Cargo.toml"
  "$RUST_DIR/soundboard/Cargo.toml"
  "$RUST_DIR/speech_synthesis/Cargo.toml"
  "$RUST_DIR/sqlite_chat/Cargo.toml"
  "$RUST_DIR/straycat_wrapper/Cargo.toml"
  "$RUST_DIR/stylophone/Cargo.toml"
  "$RUST_DIR/tetris/Cargo.toml"
  "$RUST_DIR/tetromino_sheet/Cargo.toml"
  "$RUST_DIR/tts_wrapper/Cargo.toml"
  "$RUST_DIR/tv_static_shader/Cargo.toml"
  "$RUST_DIR/voicebank_creator/Cargo.toml"
  "$RUST_DIR/webrtc_firebase/Cargo.toml"
)

for manifest in "${standalone_manifests[@]}"; do
  if [[ ! -f "$manifest" ]]; then
    echo "Skipping missing manifest: $manifest" >&2
    continue
  fi
  # Label is the path relative to repo root for readability.
  label="${manifest#$ROOT_DIR/}"
  run_for_manifest "$manifest" "$label"
done

echo "All Rust tests and clippy checks passed."
