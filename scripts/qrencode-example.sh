#!/usr/bin/env bash
# qrencode-example.sh — render a URL as a QR code in the terminal or as a PNG.
#
# Handy on headless machines (e.g. a Raspberry Pi) for moving a link —
# like a Tailscale login URL — onto your phone, since you can scan the
# code with the phone's camera.
#
# Usage:
#   ./scripts/qrencode-example.sh [url] [--png FILE]
#
# Examples:
#   ./scripts/qrencode-example.sh "https://login.tailscale.com/a/xxxx"
#   ./scripts/qrencode-example.sh --png /tmp/link.png "https://example.com"
#   ./scripts/qrencode-example.sh   # defaults to this device's Tailscale URL
#
# Requires: qrencode (sudo apt-get install qrencode)

set -euo pipefail

if ! command -v qrencode >/dev/null 2>&1; then
    echo "qrencode not installed — run: sudo apt-get install qrencode" >&2
    exit 1
fi

PNG=""
if [ "${1:-}" = "--png" ]; then
    PNG="$2"
    shift 2
fi

# Default URL: this device's Tailscale MagicDNS name, if available.
URL="${1:-}"
if [ -z "$URL" ]; then
    if command -v tailscale >/dev/null 2>&1; then
        TS_IP=$(tailscale ip -4 2>/dev/null || true)
        URL="ssh pi@${TS_IP:-tailscale-not-connected}"
    else
        URL="https://tailscale.com"
    fi
fi

echo "QR code for: $URL"
if [ -n "$PNG" ]; then
    qrencode -o "$PNG" -s 10 "$URL"
    echo "Saved PNG to $PNG"
else
    # ANSIUTF8 renders as scannable blocks in most terminals;
    # use -t UTF8 if your terminal dislikes the ANSI color codes.
    qrencode -t ANSIUTF8 "$URL"
fi
