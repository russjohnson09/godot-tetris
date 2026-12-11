#!/usr/bin/env bash
set -euo pipefail
set +x


SLACK_THREAD_TS=""

send_slack_message() {
    local text=$1
    local payload
    local response

    echo $text

    payload=$(jq -n \
        --arg channel "$SLACK_CHANNEL_ID" \
        --arg text "$text" \
        --arg thread_ts "$SLACK_THREAD_TS" \
        'if $thread_ts == ""
         then {channel: $channel, text: $text}
         else {channel: $channel, text: $text, thread_ts: $thread_ts}
         end')

    response=$(curl -fsS https://slack.com/api/chat.postMessage \
        -H "Authorization: Bearer $SLACK_BOT_TOKEN" \
        -H "Content-Type: application/json; charset=utf-8" \
        --data "$payload")

    if [[ $(jq -r '.ok' <<<"$response") != "true" ]]; then
        echo "Slack message failed: $(jq -r '.error // "unknown error"' <<<"$response")"
        return 1
    fi

    # The first message starts the thread; reuse its timestamp for subsequent posts.
    if [[ -z "$SLACK_THREAD_TS" ]]; then
        SLACK_THREAD_TS=$(jq -er '.ts' <<<"$response")
    fi
}

send_slack_message "starting new opencode implement action"
send_slack_message "starting new opencode implement action"

git config --global --add safe.directory "$PWD"
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"

# git config --unset --local core.hooksPath
git config core.hooksPath .githooks





response=$(curl -fsS https://openrouter.ai/api/v1/key -H "Authorization: Bearer $OPENROUTER_API_KEY")
remaining=$(jq -c '.data.free_model_daily_requests.remaining' <<<"$response")
if (( remaining > 0 )); then
    echo "Open router has $remaining requests left today"
    else
    echo "Openrouter free model exhausted"
    MODEL=$SECONDARY_MODEL
    echo "Using $MODEL instead"
fi

print_hours_til_midnight() {
    now=$(date -u +%s)
    midnight=$(date -u -d 'tomorrow 00:00' +%s)
    remaining_seconds_til_midnight=$((midnight - now))
    hours_til_midnight=$(($remaining_seconds_til_midnight / 3600))
    minutes_til=$(($remaining_seconds_til_midnight / 60))
    echo "Hours until reset $hours_til_midnight"
    echo "Minutes until reset $minutes_til"
}

print_hours_til_midnight

# https://www.mager.co/blog/2026-08-09-opencode-cli-commands/
#               --log-level DEBUG \
export OPENCODE_CONFIG="$PWD/opencode-configs/implement.json"


run_opencode_safely() {
    local max_attempts=3
    local attempt=1
    local sleep_time=30
    local start_head
    local status
    git status
    if [[ -n "$(git status --porcelain --untracked-files=all)" ]]; then
        echo "Working tree isn't clean; refusing to start."
        return 1
    fi

    start_head=$(git rev-parse HEAD)

    while true; do
        send_slack_message "*OpenCode run started* — model: \`$MODEL\`"
        set -x
        if npx opencode run \
            --log-level ERROR \
            --print-logs \
            --model "$MODEL" \
            --auto \
            -- "Implement BOT_TASKS.MD"; then
            return 0
        else
            status=$?
        fi
        set +x

        if [[ "$(git rev-parse HEAD)" != "$start_head" ]] ||
        [[ -n "$(git status --porcelain --untracked-files=all)" ]]; then
            send_slack_message "OpenCode failed after changing files or commits; stopping for inspection."
            return "$status"
        fi

        if (( attempt >= max_attempts )); then
            send_slack_message "OpenCode failed after $attempt attempts."
            return "$status"
        fi

        send_slack_message "No repository changes detected; retrying in ${sleep_time}s."
        sleep "$sleep_time"
        sleep_time=$((sleep_time * 2))
        ((attempt += 1))
    done
}

run_opencode_safely
# https://coderuss.slack.com/archives/G4NKS3G3D
# 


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
