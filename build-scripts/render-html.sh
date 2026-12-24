#!/usr/bin/env bash
# Entrypoint for the html-screenshot image (build-scripts/
# Dockerfile.html-screenshot). Renders an HTML file to a PNG with the
# pinned headless Chrome.
#
# Usage (inside the container; repo is mounted at /src):
#   render-html <input.html> <output.png> [WxH]
#
# Paths may be absolute container paths or relative to the working
# directory. Flags are fixed for reproducibility — do not add host-
# dependent options here.
set -euo pipefail

IN="${1:?usage: render-html <input.html> <output.png> [WxH]}"
OUT="${2:?usage: render-html <input.html> <output.png> [WxH]}"
SIZE="${3:-1280,800}"

# file:// needs an absolute path; resolve relative inputs against $PWD.
case "$IN" in
    /*) ;;
    *) IN="$PWD/$IN" ;;
esac
case "$OUT" in
    /*) ;;
    *) OUT="$PWD/$OUT" ;;
esac

mkdir -p "$(dirname "$OUT")"

exec /opt/chrome/chrome \
    --headless \
    --no-sandbox \
    --disable-gpu \
    --disable-lcd-text \
    --force-device-scale-factor=1 \
    --hide-scrollbars \
    --run-all-compositor-stages-before-draw \
    --virtual-time-budget=10000 \
    --screenshot="$OUT" \
    --window-size="$SIZE" \
    "file://$IN"
