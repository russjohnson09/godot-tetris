#!/usr/bin/env bash
# Shared functions for opencode-implement.sh and opencode-review.sh
# Source this file: source "$(dirname "${BASH_SOURCE[0]}")/opencode-common.sh"

set -euo pipefail

SLACK_THREAD_TS=""

# Common setup functions
repo_root=$(git rev-parse --show-toplevel)

send_slack_message() {
    local text=$1
    printf '%s\n' "$text"
    bash "$repo_root/scripts/send-slack-message" "$text"
}

setup_git_config() {
    git config user.name "github-actions[bot]"
    git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
}

check_openrouter_quota() {
    local response
    response=$(curl -fsS https://openrouter.ai/api/v1/key -H "Authorization: Bearer $OPENROUTER_API_KEY")
    local remaining
    remaining=$(jq -c '.data.free_model_daily_requests.remaining' <<<"$response")
    if (( remaining > 0 )); then
        send_slack_message "Open router has $remaining requests left today"
    else
        send_slack_message "Openrouter free model exhausted"
        MODEL=$SECONDARY_MODEL
        send_slack_message "Using $MODEL instead"
    fi
}

print_hours_til_midnight() {
    local now midnight remaining_seconds_til_midnight hours_til_midnight minutes_til
    now=$(date -u +%s)
    midnight=$(date -u -d 'tomorrow 00:00' +%s)
    remaining_seconds_til_midnight=$((midnight - now))
    hours_til_midnight=$((remaining_seconds_til_midnight / 3600))
    minutes_til=$((remaining_seconds_til_midnight / 60))
    send_slack_message "Hours until reset $hours_til_midnight"
    send_slack_message "Minutes until reset $minutes_til"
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

# Generic run_opencode_safely function
# Usage: run_opencode_safely "config_file" "prompt" "action_name"
run_opencode_safely() {
    local config_file=$1
    local prompt=$2
    local action_name=$3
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
    start=$(date +%s)
    while true; do
        send_slack_message "*OpenCode run started* — model: \`$MODEL\`"

        (
            while sleep 60; do
                end=$(date +%s)
                duration=$((end - start))
                send_slack_message "$duration"
            done
        ) &
        heartbeat_pid=$!
        set +x
        export OPENCODE_CONFIG="$PWD/opencode-configs/$config_file"

        if npx opencode run \
            --log-level error \
            --print-logs \
            --model "$MODEL" \
            --auto \
            -- "$prompt"; then
            send_slack_message "$action_name finished"
            opencode_stats
            send_slack_message "killing hearbeat before returning success"
            send_slack_message "killing hearbeat before returning success $heartbeat_pid"
            set -x
            kill "$heartbeat_pid" 2>/dev/null
            wait "$heartbeat_pid" 2>/dev/null
            send_slack_message "finished"
            return 0
        else
            status=$?
            send_slack_message "$action_name failed"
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
