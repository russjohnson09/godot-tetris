#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -f bin/libtripeaks_godot3.so ]; then
	./build.sh
fi
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
exec timeout "${BENCHMARK_SECONDS:-20}" xvfb-run -a "$GODOT3" --path . --video-driver GLES2 --audio-driver Dummy --print-fps --resolution 480x320
