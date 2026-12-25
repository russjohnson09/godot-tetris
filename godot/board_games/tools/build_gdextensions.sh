#!/usr/bin/env bash
# Build the Rust GDExtensions used by godot/board_games:
#   checkers_godot, chess_godot, firebase_auth_godot, klondike_godot,
#   spider_godot, tripeaks_godot, golf_godot.
#
# Each crate is its own cargo workspace with its own target/ dir,
# so the builds run in parallel without fighting over a lock.
# This mirrors .github/actions/build-board-games-gdextensions so
# local builds produce the same libraries the CI export expects.
#
# Usage: ./godot/board_games/tools/build_gdextensions.sh [--release] [--android]
#
#   --release    Build the release profile (default: debug)
#   --android    Also cross-compile Android arm64-v8a .so files via
#                cargo ndk, into each crate's
#                target/aarch64-linux-android/<profile>/ dir where
#                the .gdextension files look for them. Requires
#                cargo-ndk and an Android NDK (same discovery as
#                rust/build-all.sh).
#
# The script follows conventions from rust/build-all.sh.

set -euo pipefail

cd "$(dirname "$0")/../../.."  # repo root

PROFILE="debug"
BUILD_ANDROID=false
for arg in "$@"; do
    case "$arg" in
        --release) PROFILE="release" ;;
        --android) BUILD_ANDROID=true ;;
        *) echo "error: unknown argument '$arg' (expected --release and/or --android)" >&2; exit 2 ;;
    esac
done

profile_flag=""
if [ "$PROFILE" = "release" ]; then
    profile_flag="--release"
fi

# "<crate dir>:<package name>" relative to repo root.
CRATES=(
    "rust/checkers/checkers_godot:checkers_godot"
    "rust/chess/chess_godot:chess_godot"
    "rust/firebase/auth_godot:firebase_auth_godot"
    "rust/klondike/klondike_godot:klondike_godot"
    "rust/spider_godot:spider_godot"
    "rust/tripeaks/tripeaks_godot:tripeaks_godot"
    "rust/golf/golf_godot:golf_godot"
)

build_one() {
    local spec="$1"
    local dir="${spec%%:*}"
    local pkg="${spec#*:}"
    if [ -n "${ANDROID_ABI:-}" ]; then
        (cd "$dir" && cargo ndk -t "$ANDROID_ABI" build -p "$pkg" $profile_flag)
    else
        cargo build --manifest-path "$dir/Cargo.toml" -p "$pkg" $profile_flag
    fi
}
export -f build_one
export profile_flag

max_jobs="$(nproc 2>/dev/null || echo 4)"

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
    export ANDROID_ABI="arm64-v8a"

    echo "=== Cross-compiling Android arm64-v8a libraries (NDK: $NDK_HOME, profile: $PROFILE) ==="
else
    echo "=== Building board_games GDExtensions (profile: $PROFILE) ==="
fi

printf '%s\n' "${CRATES[@]}" | \
    xargs -P "$max_jobs" -I{} bash -c 'set -- {}; build_one "$@"' _

echo "=== board_games GDExtensions built successfully ==="
