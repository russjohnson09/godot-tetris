#!/bin/sh
set -eu
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
if [ -z "${DISPLAY:-}" ] && command -v xdpyinfo >/dev/null 2>&1; then
	for socket in /tmp/.X11-unix/X*; do
		[ -S "$socket" ] || continue
		display=":${socket##*/X}"
		if xdpyinfo -display "$display" >/dev/null 2>&1; then
			DISPLAY="$display"
			export DISPLAY
			break
		fi
	done
fi
if [ -n "${DISPLAY:-}" ]; then
	exec "$GODOT3" "$@"
fi
exec xvfb-run -a "$GODOT3" "$@"
