#!/bin/sh
# pi/model.sh - identify this Raspberry Pi model and expose its hardware facts.
#
# Run directly to print a hardware summary:
#   ./pi/model.sh
#
# Or source it from another script to set these variables:
#   . ./pi/model.sh
#     PI_MODEL     e.g. "Raspberry Pi 3 Model B Rev 1.2"
#     PI_FAMILY    one of pi3, pi4, pi5, unknown
#     PI_REVISION  board revision hex code from /proc/cpuinfo
#     PI_MEM_MB    total RAM in MiB
set -eu

model_file=/proc/device-tree/model
if [ -r "$model_file" ]; then
	PI_MODEL=$(tr -d '\0' < "$model_file")
else
	PI_MODEL=$(awk -F: '/^Model/ { sub(/^[ \t]+/, "", $2); print $2; exit }' /proc/cpuinfo 2>/dev/null || true)
fi
: "${PI_MODEL:=unknown}"

PI_REVISION=$(awk '/^Revision[ \t]*:/ { print $3; exit }' /proc/cpuinfo 2>/dev/null || true)
: "${PI_REVISION:=unknown}"

PI_MEM_MB=0
if [ -r /proc/meminfo ]; then
	PI_MEM_MB=$(( $(awk '/^MemTotal:/ { print $2 }' /proc/meminfo) / 1024 ))
fi

case "$PI_MODEL" in
	*"Raspberry Pi 3"*) PI_FAMILY=pi3 ;;
	*"Raspberry Pi 4"*) PI_FAMILY=pi4 ;;
	*"Raspberry Pi 5"*) PI_FAMILY=pi5 ;;
	*)                  PI_FAMILY=unknown ;;
esac

# Print a summary only when run directly, not when sourced.
case "$0" in
	*model.sh)
		echo "Model:     $PI_MODEL"
		echo "Family:    $PI_FAMILY"
		echo "Revision:  $PI_REVISION"
		echo "RAM:       ${PI_MEM_MB} MiB"
		;;
esac