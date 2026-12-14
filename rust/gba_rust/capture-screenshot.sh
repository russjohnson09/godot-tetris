#!/bin/sh
# (Re)capture `screenshots/gba_pong.png` headlessly with libmgba:
# builds the ROM if needed, then runs it for 500 frames while holding
# D-pad Down for the first 400 (the player paddle parks at the bottom,
# the AI scores, and its score pip is visible in the shot).
#
# Prerequisites: the ROM toolchain (see README.MD) plus libmgba-dev:
#   sudo apt install libmgba-dev        # Debian/Ubuntu
#   cc -O2 -o tools/mgba-capture tools/mgba-capture.c -lmgba
set -eu
cd "$(dirname "$0")"

if [ ! -f gba_pong.gba ]; then
    ./build-rom.sh
fi
if [ ! -x tools/mgba-capture ]; then
    cc -O2 -o tools/mgba-capture tools/mgba-capture.c -lmgba
fi

mkdir -p screenshots
./tools/mgba-capture gba_pong.gba screenshots/gba_pong.png 500 0x80:400
