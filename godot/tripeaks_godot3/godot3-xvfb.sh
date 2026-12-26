#!/bin/sh
set -eu
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
if [ -n "${DISPLAY:-}" ]; then
	exec "$GODOT3" "$@"
fi
exec xvfb-run -a "$GODOT3" "$@"
