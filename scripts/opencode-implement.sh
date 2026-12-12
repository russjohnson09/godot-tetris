#!/usr/bin/env bash
set -euo pipefail
set +x


SLACK_THREAD_TS=""


repo_root=$(git rev-parse --show-toplevel)
source "$repo_root/scripts/opencode-common.sh"


commit=$(git log -1 --format='%h %s')
branch="${GITHUB_REF_NAME:-$(git branch --show-current)}"


send_slack_message "$branch $commit"
send_slack_message "starting new opencode implement action"
git config --global --add safe.directory "$PWD"
git config core.hooksPath .githooks
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"


# Check OpenRouter quota
check_openrouter_quota


print_hours_til_midnight


export OPENCODE_CONFIG="$PWD/opencode-configs/implement.json"


run_opencode_safely "implement.json" "Implement BOT_TASKS.MD" "Implement"

