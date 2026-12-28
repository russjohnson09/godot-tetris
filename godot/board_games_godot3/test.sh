#!/bin/sh
# Run the headless Godot 3 board-games smoke tests. Requires the
# GDNative DLLs/.so in bin/ (./build.sh) and a Godot 3.x binary; point
# GODOT3 at it (default: godot3 on PATH). Import must have run once
# (see import.sh) so the asset .stex/.sample/.fontdata binaries exist.
set -eu
cd "$(dirname "$0")"

if [ ! -d bin ]; then
	echo "bin/ missing - run ./build.sh first" >&2
	exit 1
fi

GODOT3="${GODOT3:-godot3}"
for script in res://tests/smoke_all.gd res://tests/test_game_select_input.gd res://tests/test_menu_walkthrough.gd; do
	echo "--- $script ---"
	"$GODOT3" --path . -s "$script" --audio-driver Dummy "$@"
done