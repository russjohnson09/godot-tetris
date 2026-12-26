#!/bin/sh
set -eu
cd "$(dirname "$0")"
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
if command -v openbox >/dev/null 2>&1; then
	openbox >/tmp/tripeaks-openbox.log 2>&1 &
fi
exec "$GODOT3" --path . --video-driver GLES2 --audio-driver Dummy --fullscreen "$@"
