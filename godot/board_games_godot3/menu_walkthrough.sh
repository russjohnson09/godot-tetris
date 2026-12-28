#!/bin/sh
# Build every board-game GDNative crate (build.sh stages the libs into
# bin/), make sure the Godot 3 import cache exists, then run the menu
# walkthrough test: it opens the game-select page, clicks each game
# button in order (Klondike, Spider, TriPeaks, Golf, Checkers, Chess),
# verifies each scene loads with its GDNative core, and returns to the
# menu between games.
#
# Like test_game_select_input.gd, the click goes through the real input
# pipeline, so a display is required: on Linux without DISPLAY the
# script wraps the run in xvfb-run; on Windows/macOS Godot opens a
# (briefly visible) window.
#
# Env: GODOT3  Godot 3.x binary (default: godot3 on PATH)
#      NO_DEFAULT_FEATURES=1  build crates against the vendored
#          gdnative_api.json without needing GODOT3 at build time
#      SKIP_BUILD=1  skip build.sh (libs already in bin/)
#      SKIP_IMPORT=1  skip the --editor --quit import pass
set -eu
cd "$(dirname "$0")"

GODOT3="${GODOT3:-godot3}"

if [ "${SKIP_BUILD:-0}" != "1" ]; then
	./build.sh
fi
if [ ! -d bin ]; then
	echo "bin/ missing - run ./build.sh first" >&2
	exit 1
fi

if [ "${SKIP_IMPORT:-0}" != "1" ] && [ ! -d .import ]; then
	# Import cache (.import/*.stex/.sample/.fontdata) not populated yet
	# — run the editor once so it gets generated.
	if [ -z "${DISPLAY:-}" ] && command -v xvfb-run >/dev/null 2>&1; then
		xvfb-run -a "$GODOT3" --path . --editor --quit \
			--audio-driver Dummy --video-driver GLES2
	else
		"$GODOT3" --path . --editor --quit \
			--audio-driver Dummy --video-driver GLES2
	fi
fi

if [ -z "${DISPLAY:-}" ] && command -v xvfb-run >/dev/null 2>&1; then
	exec xvfb-run -a "$GODOT3" --path . \
		-s res://tests/test_menu_walkthrough.gd --audio-driver Dummy "$@"
fi
exec "$GODOT3" --path . \
	-s res://tests/test_menu_walkthrough.gd --audio-driver Dummy "$@"
