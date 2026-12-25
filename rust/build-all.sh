#!/usr/bin/env bash
# Build all Rust projects under the rust/ directory.
#
# This script:
#   1. Builds every workspace under rust/ (there is no shared
#      rust/Cargo.toml anymore — each project is its own workspace).
#   2. The per-workspace builds below cover GDExtensions and other
#      standalone projects listed in STANDALONE_DIRS.
#   3. With --android, cross-compiles the GDExtension crates that declare
#      android.*.arm64 entries in their godot/**/*.gdextension files via
#      `cargo ndk -t arm64-v8a build`, producing the
#      target/aarch64-linux-android/<profile>/lib*.so files a Godot Android
#      export embeds in the APK.
#
# Usage: ./rust/build-all.sh [--release] [--android]
#
#   --release    Build with --release flag instead of debug
#   --android    Also cross-compile the Android (arm64-v8a) GDExtension
#                libraries. Requires cargo-ndk (`cargo install
#                cargo-ndk --locked`) and an Android NDK; the NDK is
#                located via ANDROID_NDK_HOME, ANDROID_NDK_ROOT, or the
#                newest version under $ANDROID_SDK_ROOT/ndk (or the
#                default SDK location on Windows).
#
# The script follows conventions from other scripts in this repo
# (e.g., rust/gba_rust/build-rom.sh).

set -euo pipefail

cd "$(dirname "$0")"  # ensure we're in the rust/ directory

# Parse optional profile argument
PROFILE="debug"
BUILD_ANDROID=false
for arg in "$@"; do
    case "$arg" in
        --release) PROFILE="release" ;;
        --android) BUILD_ANDROID=true ;;
        *) echo "error: unknown argument '$arg' (expected --release and/or --android)" >&2; exit 2 ;;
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
    "checkers/checkers_godot"
    "klondike/klondike_godot"
    "spider_godot"
    "tripeaks/tripeaks_godot"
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
    "firebase/auth_godot"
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
    "p2p_transport"
    "sega_genesis_sound"
)

for dir in "${STANDALONE_DIRS[@]}"; do
    if [ -f "$dir/Cargo.toml" ]; then
        echo "=== Building standalone workspace: $dir ==="
        (cd "$dir" && cargo build --profile "$PROFILE")
    fi
done

# GDExtension crates whose godot/**/*.gdextension files declare
# android.*.arm64 library paths under target/aarch64-linux-android/.
# Format: "<crate dir>:<package name>[:<target dir>]". cargo-ndk must run
# inside a directory containing a Cargo.toml (it resolves the workspace
# via `cargo metadata` in the current directory). The optional third
# field is a target/ directory (relative to rust/) that overrides
# CARGO_TARGET_DIR — needed when the crate is a member of a parent
# workspace whose root is not the directory the .gdextension paths point
# at (secure_password_store_godot builds into the secure_password_store
# workspace's target/ by default, but its .gdextension expects the .so
# under secure_password_store_godot/target/).
ANDROID_CRATES=(
    "checkers/checkers_godot:checkers_godot"
    "firebase/auth_godot:firebase_auth_godot"
    "spider_godot:spider_godot"
    "klondike/klondike_godot:klondike_godot"
    "tripeaks/tripeaks_godot:tripeaks_godot"
    "secure_password_store:secure_password_store_godot:secure_password_store/secure_password_store_godot/target"
    "othello:othello_godot"
    "example_godot_extension:example_godot_extension"
)

if [ "$BUILD_ANDROID" = true ]; then
    if ! cargo ndk --version >/dev/null 2>&1; then
        echo "error: --android requires cargo-ndk (cargo install cargo-ndk --locked)" >&2
        exit 1
    fi

    # Locate the Android NDK: explicit env vars first, then the newest
    # version installed under the SDK's ndk/ directory.
    NDK_HOME="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
    if [ -z "$NDK_HOME" ]; then
        SDK_ROOT="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}"
        if [ -z "$SDK_ROOT" ] && [ -n "${LOCALAPPDATA:-}" ]; then
            SDK_ROOT="$LOCALAPPDATA/Android/Sdk"
        fi
        if [ -n "$SDK_ROOT" ] && [ -d "$SDK_ROOT/ndk" ]; then
            NDK_HOME="$(ls -d "$SDK_ROOT"/ndk/*/ 2>/dev/null | sort -V | tail -1)"
            NDK_HOME="${NDK_HOME%/}"
        fi
    fi
    if [ -z "$NDK_HOME" ] || [ ! -d "$NDK_HOME" ]; then
        echo "error: --android requires an Android NDK; set ANDROID_NDK_HOME" >&2
        exit 1
    fi
    export ANDROID_NDK_HOME="$NDK_HOME"

    profile_flag=""
    if [ "$PROFILE" = "release" ]; then
        profile_flag="--release"
    fi

    echo "=== Cross-compiling Android arm64-v8a libraries (NDK: $NDK_HOME, profile: $PROFILE) ==="
    for spec in "${ANDROID_CRATES[@]}"; do
        dir="${spec%%:*}"
        rest="${spec#*:}"
        pkg="${rest%%:*}"
        target_dir=""
        if [ "$rest" != "$pkg" ]; then
            target_dir="$PWD/${rest#*:}"
        fi
        if [ -f "$dir/Cargo.toml" ]; then
            echo "=== Building Android library: $pkg ($dir) ==="
            (
                cd "$dir" || exit 1
                if [ -n "$target_dir" ]; then
                    export CARGO_TARGET_DIR="$target_dir"
                fi
                cargo ndk -t arm64-v8a build -p "$pkg" $profile_flag
            )
        fi
    done
fi

echo "=== All Rust projects built successfully ==="
