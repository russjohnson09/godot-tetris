#!/bin/sh
set -eu
cd "$(dirname "$0")"
./build.sh
./import.sh

have_usable_x_display() {
	if [ -n "${DISPLAY:-}" ]; then
		return 0
	fi
	if ! command -v xdpyinfo >/dev/null 2>&1; then
		return 1
	fi
	for socket in /tmp/.X11-unix/X*; do
		[ -S "$socket" ] || continue
		display=":${socket##*/X}"
		if xdpyinfo -display "$display" >/dev/null 2>&1; then
			return 0
		fi
	done
	return 1
}

console_tty=$(tty 2>/dev/null || true)
case "$console_tty" in
	/dev/tty[0-9]*)
		if [ -z "${DISPLAY:-}" ] && ! have_usable_x_display && command -v startx >/dev/null 2>&1 && [ "${TRIPEAKS_NO_XINIT:-0}" != "1" ]; then
			echo "No X display found; starting a temporary X server on this console."
			exec startx "$PWD/run_display_client.sh" "$@"
		fi
		;;
esac

exec ./godot3-xvfb.sh --path . --video-driver GLES2 --audio-driver Dummy "$@"
