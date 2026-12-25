#!/usr/bin/env bash
# ssh-pi.sh — locate a Raspberry Pi on the LAN by MAC OUI and SSH in.
#
# Usage:
#   ./scripts/ssh-pi.sh [user] [subnet]
#
#   user    Pi login (the username set in Raspberry Pi Imager).
#           Defaults to "pi".
#   subnet  IPv4 subnet to ping-sweep if the Pi isn't in the ARP
#           table yet. Defaults to 192.168.1.
#
# The Pi is identified by its MAC address OUI (Raspberry Pi
# Foundation ranges). If several Pis are online, the first match
# wins — narrow it by SSHing to a known IP instead.

set -euo pipefail

USER="${1:-pi}"
SUBNET="${2:-192.168.1}"

# Raspberry Pi Foundation OUIs (b8:27:eb, dc:a6:32, e4:5f:01,
# 28:cd:c1, d8:3a:dd, 2c:cf:67 — arp -a prints them dash-separated)
PI_OUI_PATTERN='b8-27-eb|dc-a6-32|e4-5f-01|28-cd-c1|d8-3a-dd|2c-cf-67'

ip=$(arp -a | tr -d '\r' | grep -iE "$PI_OUI_PATTERN" | awk '{print $1}' | head -1 || true)

if [ -z "${ip:-}" ]; then
    echo "No Raspberry Pi in the ARP table — ping-sweeping $SUBNET first..." >&2
    # shellcheck disable=SC2016
    for i in $(seq 1 254); do
        ping -n 1 -w 100 "$SUBNET.$i" >/dev/null 2>&1 || true
    done
    ip=$(arp -a | tr -d '\r' | grep -iE "$PI_OUI_PATTERN" | awk '{print $1}' | head -1 || true)
fi

if [ -z "${ip:-}" ]; then
    echo "Still no Raspberry Pi found on $SUBNET." >&2
    echo "Check that the Pi is powered, on Wi-Fi/Ethernet, and try the" >&2
    echo "router's client list to confirm its IP." >&2
    exit 1
fi

echo "Found Pi at $ip — connecting as $USER..."
exec ssh "$USER@$ip"
