#!/bin/sh
set -eu
cd "$(dirname "$0")"
GODOT3="${GODOT3:-godot3}"
if [ -z "${DISPLAY:-}" ] && command -v xvfb-run >/dev/null 2>&1; then
	exec xvfb-run -a "$GODOT3" --path . tests/smoke.tscn "$@"
fi
exec "$GODOT3" --path . tests/smoke.tscn "$@"