#!/usr/bin/env bash
# Render an HTML file to a PNG screenshot using the pinned headless
# Chrome in build-scripts/Dockerfile.html-screenshot, so the output is
# byte-identical on any machine with Docker.
#
# Usage:
#   ./build-scripts/render-html-screenshot.sh <input.html> <output.png> [WxH] [image]
#
#   input.html / output.png  Paths relative to the repo root (or absolute
#                            paths inside the repo).
#   WxH                      Optional window size (default 1280,800).
#   image                    Optional image tag
#                            (default godot-tetris/html-screenshot:latest).
#
# Example:
#   ./build-scripts/render-html-screenshot.sh \
#     docs/game_docs/gdd/klondike/board_setup.html \
#     docs/game_docs/gdd/klondike/board_setup.png \
#     1040,620
#
# Build the image first (from repo root):
#   docker build -f build-scripts/Dockerfile.html-screenshot \
#     -t godot-tetris/html-screenshot:latest .
#
# Requires Docker. The whole repo is mounted at /src inside the
# container so relative asset paths in the HTML (e.g. @font-face URLs
# into godot/board_games/assets/fonts/) resolve exactly as they do in
# a local checkout.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
# Docker needs a host path it understands: `pwd -W` gives the Windows
# form (D:/...) under Git Bash; plain `pwd` on Linux/macOS.
HOST_ROOT="$(cd "$REPO_ROOT" && { pwd -W 2>/dev/null || pwd; })"

IMAGE="${4:-godot-tetris/html-screenshot:latest}"
SIZE="${3:-1280,800}"
IN="${1:?usage: render-html-screenshot.sh <input.html> <output.png> [WxH] [image]}"
OUT="${2:?usage: render-html-screenshot.sh <input.html> <output.png> [WxH] [image]}"

# Convert each path to its /src/... form inside the container. Absolute
# host paths must live under the repo; relative paths are taken as
# repo-root-relative.
to_container_path() {
    local p="$1"
    case "$p" in
        /*)
            # Already absolute: strip whichever host-root prefix matches.
            case "$p" in
                "$REPO_ROOT"/*) printf '/src/%s\n' "${p#"$REPO_ROOT"/}" ;;
                "$HOST_ROOT"/*) printf '/src/%s\n' "${p#"$HOST_ROOT"/}" ;;
                *) echo "error: path must be inside the repo: $p" >&2; return 2 ;;
            esac
            ;;
        *) printf '/src/%s\n' "$p" ;;
    esac
}

IN="$(to_container_path "$IN")"
OUT="$(to_container_path "$OUT")"

# MSYS2_ARG_CONV_EXCL stops Git Bash from rewriting the container paths
# (/src/...) into Windows paths; HOST_ROOT is already in a form Docker
# accepts on every platform.
MSYS2_ARG_CONV_EXCL='*' docker run --rm \
    -v "$HOST_ROOT:/src" \
    "$IMAGE" \
    "$IN" "$OUT" "$SIZE"

echo "Wrote $OUT"
