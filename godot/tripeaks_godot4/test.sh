#!/bin/sh
set -eu
cd "$(dirname "$0")"
GODOT4="${GODOT4:-godot}"
if [ ! -x "$GODOT4" ] && [ -x "$HOME/.local/bin/godot" ]; then
	GODOT4="$HOME/.local/bin/godot"
fi
exec "$GODOT4" --headless --path . -s res://tests/test_tripeaks_godot4.gd "$@"
