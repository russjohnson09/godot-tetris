#!/bin/sh
set -eu
cd "$(dirname "$0")"
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
texture_count=$(find .import -name '*.stex' 2>/dev/null | wc -l)
sample_count=$(find .import -name '*.sample' 2>/dev/null | wc -l)
if [ "${FORCE_IMPORT:-0}" != "1" ] && [ "$texture_count" -ge 61 ] && [ "$sample_count" -ge 4 ]; then
	exit 0
fi
exec timeout "${IMPORT_TIMEOUT_SECONDS:-420}" xvfb-run -a "$GODOT3" --path . --editor --quit --video-driver GLES2 --audio-driver Dummy
