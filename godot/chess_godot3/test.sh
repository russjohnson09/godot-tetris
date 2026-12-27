#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -f bin/libchess_godot3.so ]; then
	./build.sh
fi
GODOT3="${GODOT3:-godot3}"
exec "$GODOT3" --path . tests/smoke.tscn "$@"
