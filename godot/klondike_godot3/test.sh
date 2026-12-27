#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -f bin/libklondike_godot3.so ]; then
	./build.sh
fi
# The "Server" gdnlib entry covers headless builds; for a desktop
# Godot 3 binary point GODOT3 at it (use xvfb-run when there is no
# display).
GODOT3="${GODOT3:-godot3}"
exec "$GODOT3" --path . tests/smoke.tscn "$@"
