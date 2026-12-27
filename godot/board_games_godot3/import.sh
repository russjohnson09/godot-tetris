#!/bin/sh
# Import assets into Godot 3's .import cache (generates the
# .stex/.sample/.fontdata binaries the sidecars point at). Runs the
# editor once and quits; needs a display (use xvfb-run headless on CI,
# like the other godot/*_godot3 projects).
set -eu
cd "$(dirname "$0")"
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
exec "$GODOT3" --path . --editor --quit --audio-driver Dummy --video-driver GLES2 "$@"