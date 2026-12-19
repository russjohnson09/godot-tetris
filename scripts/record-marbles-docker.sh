#!/usr/bin/env bash
# Record godot/marbles with the generic Docker recorder
# (build-scripts/Dockerfile.record + record-game-video.sh).
#
# Headless: runs Godot under Xvfb inside Docker with software OpenGL and
# captures x11grab video + PulseAudio audio. Marbles is a self-playing
# screensaver, so no keystrokes are sent -- it just records whatever it
# does on its own. No host window, GPU, or sound card needed.
#
# Usage:
#   scripts/record-marbles-docker.sh
#
# Configuration (environment variables, all optional):
#   RECORD_SECONDS    Seconds of gameplay to record (default 20)
#   OUTPUT            Output file, relative to the repo root
#                     (default recordings/marbles_docker.mp4)
#   RECORD_IMAGE      Docker image tag (default godot-tetris/record:latest)
#   SKIP_BUILD=1      Reuse the image without rebuilding it first
#   KEYS              Optional space-separated xdotool keys sent once
#                     after startup, e.g. KEYS="3" for the "lots" pin
#                     layout (default: none -- the screensaver plays
#                     itself)
#
# Any other record-game-video.sh variable (WIDTH, HEIGHT, FPS, AUDIO,
# IMPORT, ...) can be passed through the environment too.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${REPO_ROOT}"

# Git Bash rewrites container paths like /workspace and /out into
# Windows paths unless path conversion is disabled.
export MSYS_NO_PATHCONV=1

IMAGE="${RECORD_IMAGE:-godot-tetris/record:latest}"
RECORD_SECONDS="${RECORD_SECONDS:-20}"
OUTPUT="${OUTPUT:-recordings/marbles_docker.mp4}"
KEYS="${KEYS:-}"

if [ "${SKIP_BUILD:-0}" != "1" ]; then
    echo "==> Building ${IMAGE}"
    docker build -f build-scripts/Dockerfile.record -t "${IMAGE}" .
fi

# OUTPUT is relative to the repo root; mount the root at /out so any
# repo-relative path works.
case "${OUTPUT}" in
    /*|[A-Za-z]:*) echo "ERROR: OUTPUT must be a repo-relative path" >&2; exit 1 ;;
esac
mkdir -p "$(dirname "${OUTPUT}")"

echo "==> Recording godot/marbles -> ${OUTPUT} (${RECORD_SECONDS}s)"
docker run --rm \
    -v "${REPO_ROOT}:/workspace" \
    -v "${REPO_ROOT}:/out" \
    -e GODOT_PROJECT_DIR=/workspace/godot/marbles \
    -e RECORD_OUTPUT="/out/${OUTPUT}" \
    -e WIDTH=1024 \
    -e HEIGHT=768 \
    -e RECORD_SECONDS="${RECORD_SECONDS}" \
    -e INPUT_KEYS="${KEYS}" \
    "${IMAGE}"
