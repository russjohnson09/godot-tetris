#!/usr/bin/env bash
set -euo pipefail
set +x


SLACK_THREAD_TS=""


repo_root=$(git rev-parse --show-toplevel)


# shellcheck source=scripts/opencode-common.sh
source "$repo_root/scripts/opencode-common.sh"


commit=$(git log -1 --format='%h %s')
branch="${GITHUB_REF_NAME:-$(git branch --show-current)}"


send_slack_message "$branch $commit"
send_slack_message "starting new opencode implement action"


git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"


# Check OpenRouter quota
check_openrouter_quota


print_hours_til_midnight


export OPENCODE_CONFIG="$PWD/opencode-configs/implement.json"


run_opencode_safely "implement.json" "Implement BOT_TASKS.MD" "Implement"


stats_json=$(npx opencode stats --format json)
stats_pretty=$(jq -r 'tojson' <<<"$stats_json")

message=$(printf '*OpenCode stats*\n```json\n%s\n```' "$stats_pretty")

payload=$(jq -n \
  --arg channel "$SLACK_CHANNEL_ID" \
  --arg text "$message" \
  '{channel: $channel, text: $text}')

slack_response=$(curl -fsS https://slack.com/api/chat.postMessage \
  -H "Authorization: Bearer $SLACK_BOT_TOKEN" \
  -H "Content-Type: application/json; charset=utf-8" \
  --data "$payload")

if [[ $(jq -r '.ok' <<<"$slack_response") != "true" ]]; then
  echo "Slack message failed: $(jq -r '.error // "unknown error"' <<<"$slack_response")"
  exit 1
fi
