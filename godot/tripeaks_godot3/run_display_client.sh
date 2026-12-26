#!/bin/sh
set -eu
cd "$(dirname "$0")"
if command -v openbox >/dev/null 2>&1; then
	openbox >/tmp/tripeaks-openbox.log 2>&1 &
fi
exec ./run_godot_logged.sh --fullscreen "$@"
