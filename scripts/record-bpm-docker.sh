#!/usr/bin/env bash
# Record godot/bpm with the generic Docker recorder
# (build-scripts/Dockerfile.record + record-game-video.sh).
#
# Headless: runs Godot under Xvfb inside Docker with software OpenGL,
# sends Space keystrokes via xdotool to tap the BPM, and captures
# x11grab video + PulseAudio audio (the tap.wav clicks are audible in
# the MP4). No host window, GPU, or sound card needed.
#
# Usage:
#   scripts/record-bpm-docker.sh
#
# Configuration (environment variables, all optional):
#   BPM               Target tap tempo; sets KEY_DELAY automatically
#                     (default 120 -> ~0.3s between taps)
#   KEY_DELAY         Override seconds between taps (default: derived
#                     from BPM, minus focus-check overhead)
#   TAPS              Number of Space keystrokes to send (default 40)
#   RECORD_SECONDS    Seconds recorded after the taps finish (default 10)
#   OUTPUT            Output file, relative to the repo root
#                     (default recordings/bpm_docker.mp4)
#   RECORD_IMAGE      Docker image tag (default godot-tetris/record:latest)
#   SKIP_BUILD=1      Reuse the image without rebuilding it first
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
BPM="${BPM:-120}"
TAPS="${TAPS:-40}"
RECORD_SECONDS="${RECORD_SECONDS:-10}"
OUTPUT="${OUTPUT:-recordings/bpm_docker.mp4}"

# Tap interval is 60/BPM seconds; send_key also spends a moment on the
# focus check, so shave ~0.2s off the delay to land near the target BPM.
if [ -z "${KEY_DELAY:-}" ]; then
    KEY_DELAY="$(awk -v bpm="${BPM}" 'BEGIN { d = 60/bpm - 0.2; print (d < 0.05 ? 0.05 : d) }')"
fi
INPUT_KEYS="$(for _ in $(seq "${TAPS}"); do printf 'space '; done)"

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

echo "==> Recording godot/bpm -> ${OUTPUT} (${TAPS} taps @ ~${BPM} BPM)"
docker run --rm \
    -v "${REPO_ROOT}:/workspace" \
    -v "${REPO_ROOT}:/out" \
    -e GODOT_PROJECT_DIR=/workspace/godot/bpm \
    -e RECORD_OUTPUT="/out/${OUTPUT}" \
    -e WIDTH=480 \
    -e HEIGHT=800 \
    -e RECORD_SECONDS="${RECORD_SECONDS}" \
    -e KEY_DELAY="${KEY_DELAY}" \
    -e INPUT_KEYS="${INPUT_KEYS}" \
    "${IMAGE}"
