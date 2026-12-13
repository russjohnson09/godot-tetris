#!/usr/bin/env bash
set -euo pipefail
set +x


SLACK_THREAD_TS=""


repo_root=$(git rev-parse --show-toplevel)
source "$repo_root/scripts/opencode-common.sh"


commit=$(git log -1 --format='%h %s')
branch="${GITHUB_REF_NAME:-$(git branch --show-current)}"

git config --global user.name "github-actions[bot]"
git config --global user.email "41898282+github-actions[bot]@users.noreply.github.com"
git config core.hooksPath .githooks

send_slack_message "$branch $commit"
send_slack_message "starting new opencode review action"
opencode_stats

setup_git_config


# Check OpenRouter quota
check_openrouter_quota


print_hours_til_midnight


export OPENCODE_CONFIG="$PWD/opencode-configs/review.json"

# Unique OpenRouter billing tag for this flow (see
# docs/OPENROUTER_BILLING_TAG.MD). The matching attribution headers
# are set in opencode-configs/review.json; script-tools passes
# this tag to the opencode child process and reports it to Slack.
export OPENCODE_OPENROUTER_TAG="godot-tetris-opencode-review"


run_opencode_safely "review.json" "Review" "Review"
# https://coderuss.slack.com/archives/G4NKS3G3D
