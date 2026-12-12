#!/usr/bin/env bash
set -euo pipefail
set +x

SLACK_THREAD_TS=""
repo_root=$(git rev-parse --show-toplevel)
source "$repo_root/scripts/opencode-common.sh"

send_slack_message() {
    local text=$1
    printf '%s\n' "$text"
    bash "$repo_root/scripts/send-slack-message" "$text"
}

opencode_stats() {
    set -x
    echo "start stats"
    npx opencode --help
    npx opencode --version
    npx opencode stats --help
    local stats_var
    stats_var=$(npx opencode stats --full; printf '.')
    stats_var=${stats_var%.}
    printf '%s' "$stats_var"
    send_slack_message "$stats_var"
}

commit=$(git log -1 --format='%h %s')
branch="${GITHUB_REF_NAME:-$(git branch --show-current)}"

send_slack_message "$branch $commit"
send_slack_message "starting new opencode review action"
opencode_stats

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"

response=$(curl -fsS https://openrouter.ai/api/v1/key -H "Authorization: Bearer $OPENROUTER_API_KEY")
remaining=$(jq -c '.data.free_model_daily_requests.remaining' <<<"$response")
if (( remaining > 0 )); then
    send_slack_message "Open router has $remaining requests left today"
else
    send_slack_message "Openrouter free model exhausted"
    MODEL=$SECONDARY_MODEL
    send_slack_message "Using $MODEL instead"
fi

print_hours_til_midnight() {
    now=$(date -u +%s)
    midnight=$(date -u -d 'tomorrow 00:00' +%s)
    remaining_seconds_til_midnight=$((midnight - now))
    hours_til_midnight=$(($remaining_seconds_til_midnight / 3600))
    minutes_til=$(($remaining_seconds_til_midnight / 60))
    send_slack_message "Hours until reset $hours_til_midnight"
    send_slack_message "Minutes until reset $minutes_til"
}

print_hours_til_midnight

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

        (
            while sleep 60; do
                opencode_stats
            done
        ) &
        heartbeat_pid=$!
        set +x
        export OPENCODE_CONFIG="$PWD/opencode-configs/review.json"

        if npx opencode run \
            --log-level ERROR \
            --print-logs \
            --model "$MODEL" \
            --auto \
            -- "Review"; then
            send_slack_message "finished"
            return 0
        else
            send_slack_message "failed"
            status=$?
        fi

        opencode_stats
        
        set +x
        kill "$heartbeat_pid" 2>/dev/null
        wait "$heartbeat_pid" 2>/dev/null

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