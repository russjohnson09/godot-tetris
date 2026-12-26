#!/bin/sh
set -eu
cd "$(dirname "$0")"
GODOT4="${GODOT4:-godot}"
if [ ! -x "$GODOT4" ] && [ -x "$HOME/.local/bin/godot" ]; then
	GODOT4="$HOME/.local/bin/godot"
fi
exec timeout "${IMPORT_TIMEOUT_SECONDS:-420}" "$GODOT4" --headless --path . --import
