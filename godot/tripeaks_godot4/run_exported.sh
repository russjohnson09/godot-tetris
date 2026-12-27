#!/bin/sh
set -eu
cd "$(dirname "$0")"

# Runs the EXPORTED TriPeaks game (godot/tripeaks_godot4/Dockerfile) with
# the same display handling and perf harness as run.sh, but without the
# editor/build steps: the exported binary is self-contained (embedded PCK)
# and needs only libtripeaks_godot.so next to it.
#
# Copy the Docker image's /out files next to this script:
#   out/tripeaks-godot4
#   out/libtripeaks_godot.so
# or point TRIPEAKS_GAME at the binary (its library must sit beside it).

GAME="${TRIPEAKS_GAME:-$PWD/tripeaks-godot4}"
if [ ! -x "$GAME" ]; then
	echo "Exported game not found: $GAME" >&2
	echo "Copy out/tripeaks-godot4 and out/libtripeaks_godot.so (from the" >&2
	echo "godot/tripeaks_godot4/Dockerfile build) next to this script." >&2
	exit 1
fi
if [ ! -f "$(dirname "$GAME")/libtripeaks_godot.so" ]; then
	echo "GDExtension library libtripeaks_godot.so not found next to the game binary." >&2
	exit 1
fi

# The exported game bakes settings from the PCK, but two must be overridden
# via override.cfg next to the executable (the main-pack location Godot
# reads):
#   * run/flush_stdout_on_print=true — REQUIRED for FPS capture: release
#     templates default to false, so --print-fps output stays buffered and
#     never reaches the engine log / perf_monitor.py.
#   * run/low_processor_mode=false — optional (TRIPEAKS_CONTINUOUS_RENDERING):
#     makes --print-fps log every rendered frame instead of only on redraws.
if [ ! -w "$(dirname "$GAME")" ]; then
	echo "run_exported.sh cannot write override.cfg next to the game binary: $(dirname "$GAME") is not writable" >&2
	exit 1
fi
{
	printf '[application]\n'
	printf 'run/flush_stdout_on_print=true\n'
	if [ "${TRIPEAKS_CONTINUOUS_RENDERING:-0}" = "1" ]; then
		printf 'run/low_processor_mode=false\n'
	fi
} > "$(dirname "$GAME")/override.cfg"
cleanup_override() {
	rm -f "$(dirname "$GAME")/override.cfg"
}
trap cleanup_override EXIT
if [ "${TRIPEAKS_CONTINUOUS_RENDERING:-0}" = "1" ]; then
	echo "Continuous rendering enabled for this run; FPS counts continuous redraws."
else
	echo "Low processor mode is active; FPS is only logged when frames are rendered."
fi

find_usable_x_display() {
	if [ -n "${DISPLAY:-}" ]; then
		printf '%s\n' "$DISPLAY"
		return 0
	fi
	if ! command -v xdpyinfo >/dev/null 2>&1; then
		return 1
	fi
	for socket in /tmp/.X11-unix/X*; do
		[ -S "$socket" ] || continue
		display=":${socket##*/X}"
		if xdpyinfo -display "$display" >/dev/null 2>&1; then
			printf '%s\n' "$display"
			return 0
		fi
	done
	return 1
}

console_tty=$(tty 2>/dev/null || true)
case "$console_tty" in
	/dev/tty[0-9]*)
		if [ -z "${DISPLAY:-}" ] && ! find_usable_x_display >/dev/null 2>&1 && command -v startx >/dev/null 2>&1 && [ "${TRIPEAKS_NO_XINIT:-0}" != "1" ]; then
			echo "No X display found; starting a temporary X server on this console."
			set +e
			startx "$PWD/run_exported_display_client.sh" "$@"
			rc=$?
			set -e
			exit "$rc"
		fi
		;;
esac

display=$(find_usable_x_display 2>/dev/null || true)
set +e
if [ -n "$display" ]; then
	DISPLAY="$display"
	export DISPLAY
	./run_exported_logged.sh "$@"
	rc=$?
else
	if [ -z "${TRIPEAKS_AUDIO_DRIVER+x}" ]; then
		TRIPEAKS_AUDIO_DRIVER=Dummy
		export TRIPEAKS_AUDIO_DRIVER
	fi
	xvfb-run -a ./run_exported_logged.sh "$@"
	rc=$?
fi
set -e
exit "$rc"