#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -f bin/libtripeaks_godot3.so ]; then
	./build.sh
fi
./import.sh
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
exec xvfb-run -a "$GODOT3" --path . tests/test_runner.tscn --video-driver GLES2 --audio-driver Dummy "$@"
