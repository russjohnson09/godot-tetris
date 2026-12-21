#!/usr/bin/env bash
# Build all Rust projects under the rust/ directory.
#
# This script:
#   1. Builds all workspace members via `cargo build --workspace`.
#   2. Builds each standalone workspace (GDExtensions and other excluded projects)
#      that are listed in rust/Cargo.toml's `exclude` array.
#
# Usage: ./rust/build-all.sh [--release]
#
#   --release    Build with --release flag instead of debug
#
# The script follows conventions from other scripts in this repo
# (e.g., rust/gba_rust/build-rom.sh).

set -euo pipefail

cd "$(dirname "$0")"  # ensure we're in the rust/ directory

# Parse optional profile argument
PROFILE="debug"
if [ "${1:-}" = "--release" ]; then
    PROFILE="release"
fi

echo "=== Building Rust workspace members (profile: $PROFILE) ==="
cargo build --workspace --profile "$PROFILE"

# Standalone workspaces excluded from the main rust workspace
# (listed in rust/Cargo.toml's `exclude` array). Each has its own Cargo.toml
# and must be built individually.
STANDALONE_DIRS=(
    "checkers/checkers_godot"
    "klondike/klondike_godot"
    "spider_godot"
    "crt_warp_shader"
    "example_godot_extension"
    "gba_rust"
    "golf_kids"
    "loss"
    "microphone"
    "openrouter_chat"
    "othello"
    "p2p_chat"
    "secure_password_store"
    "firebase/note_taker"
    "soundboard"
    "speech_synthesis"
    "straycat_wrapper"
    "stylophone"
    "tetris"
    "tetromino_sheet"
    "tts_wrapper"
    "tv_static_shader"
    "voicebank_creator"
    "webrtc_firebase"
    "sega_genesis_sound"
)

for dir in "${STANDALONE_DIRS[@]}"; do
    full_path="rust/$dir"
    if [ -f "$full_path/Cargo.toml" ]; then
        echo "=== Building standalone workspace: $dir ==="
        cd "$full_path"
        cargo build --profile "$PROFILE"
        cd rust
    fi
done

echo "=== All Rust projects built successfully ==="
