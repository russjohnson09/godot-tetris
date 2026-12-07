#!/usr/bin/env bash
set -euo pipefail

message_file="BOT_SUMMARY.MD"
bot_name="github-actions[bot]"
bot_email="41898282+github-actions[bot]@users.noreply.github.com"

if [[ ! -f "$message_file" ]]; then
  echo "Error: $message_file not found." >&2
  exit 1
fi

GIT_AUTHOR_NAME="$bot_name" \
GIT_AUTHOR_EMAIL="$bot_email" \
GIT_COMMITTER_NAME="$bot_name" \
GIT_COMMITTER_EMAIL="$bot_email" \
git commit -F "$message_file"

: > "$message_file"
