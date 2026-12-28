#!/usr/bin/env bash
# Build all Rust projects under the rust/ directory.
#
# This script:
#   1. Builds every workspace under rust/ (there is no shared
#      rust/Cargo.toml anymore — each project is its own workspace).
#   2. The Godot 3 GDNative extension crates live under
#      godot/*_godot3/rust/ (own workspaces, not part of rust/); build
#      them with godot/<project>/build.sh or cargo directly.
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
for arg in "$@"; do
    case "$arg" in
        --release) PROFILE="release" ;;
        *) echo "error: unknown argument '$arg' (expected --release)" >&2; exit 2 ;;
    esac
done

# There is no shared rust/Cargo.toml workspace anymore — every game
# and tool is its own workspace, all built individually below.

# Standalone workspaces. Each has its own Cargo.toml and must be built
# individually. Paths are relative to this rust/ directory. The
# per-game workspaces split out of the old shared ggez workspace are
# listed first.
STANDALONE_DIRS=(
    "canasta"
    "checkers"
    "chess"
    "chinese_checkers"
    "golf"
    "klondike"
    "mancala"
    "math_quiz"
    "marbles"
    "racing"
    "peggle"
    "pyramid"
    "scrabble"
    "tower_of_hanoi"
    "wine_glasses"
    "spider_solitaire"
    "tripeaks"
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
    "voicebank_creator"
    "webrtc_firebase"
    "p2p_transport"
    "sega_genesis_sound"
)

for dir in "${STANDALONE_DIRS[@]}"; do
    if [ -f "$dir/Cargo.toml" ]; then
        echo "=== Building standalone workspace: $dir ==="
        (cd "$dir" && cargo build --profile "$PROFILE")
    fi
done

echo "=== All Rust projects built successfully ==="
