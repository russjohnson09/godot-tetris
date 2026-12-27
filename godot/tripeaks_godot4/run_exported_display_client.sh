#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Display client for the exported game, used by run_exported.sh's startx
# path (console TTY with no X server): start a window manager FIRST, then
# the game. Godot's --fullscreen relies on EWMH (_NET_WM_STATE_FULLSCREEN),
# which only a WM honors — without one the window stays at the project's
# 480x320 size. Mirrors run_display_client.sh (editor flow).
if command -v openbox >/dev/null 2>&1; then
	openbox >/tmp/tripeaks-godot4-openbox.log 2>&1 &
fi
exec ./run_exported_logged.sh --fullscreen "$@"