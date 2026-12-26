#!/bin/sh
set -eu
cd "$(dirname "$0")"
./build.sh
./import.sh

if [ "${TRIPEAKS_CONTINUOUS_RENDERING:-0}" = "1" ]; then
	if [ -e override.cfg ]; then
		echo "run.sh cannot force continuous rendering while override.cfg exists" >&2
		exit 1
	fi
	cat > override.cfg <<'OVERRIDE'
[application]
run/low_processor_mode=false
OVERRIDE
	cleanup_override() {
		rm -f override.cfg
	}
	trap cleanup_override EXIT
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
			startx "$PWD/run_display_client.sh" "$@"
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
	./run_godot_logged.sh "$@"
	rc=$?
else
	if [ -z "${TRIPEAKS_AUDIO_DRIVER+x}" ]; then
		TRIPEAKS_AUDIO_DRIVER=Dummy
		export TRIPEAKS_AUDIO_DRIVER
	fi
	xvfb-run -a ./run_godot_logged.sh "$@"
	rc=$?
fi
set -e
exit "$rc"
