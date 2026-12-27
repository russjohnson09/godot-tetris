#!/bin/sh
set -eu
cd "$(dirname "$0")"
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
if [ -n "${DISPLAY:-}" ]; then
	exec "$GODOT3" --path . --video-driver GLES2 "$@"
fi
exec xvfb-run -a "$GODOT3" --path . --video-driver GLES2 --audio-driver Dummy "$@"
