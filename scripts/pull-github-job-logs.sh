#!/usr/bin/env bash
set -euo pipefail

# Pull full log details for a GitHub Actions job using gh CLI.
# Usage:
#   ./scripts/pull-github-job-logs.sh <job-id>
#   ./scripts/pull-github-job-logs.sh <owner/repo> <job-id>
#
# If owner/repo is omitted, the script will attempt to determine it from
# the git remote origin URL. The script expects to be run from within
# the repository root (where `git remote -v` shows the GitHub origin).

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# ---------- argument handling ----------
if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <job-id> [owner/repo]" >&2
  exit 1
fi

job_id="$1"
owner_repo="${2:-}"

# Determine owner/repo if not provided
if [[ -z "$owner_repo" ]]; then
  # Try to read from git remote origin URL
  remote_url="$(git config --get remote.origin.url 2>/dev/null || echo "")"
  if [[ -n "$remote_url" ]]; then
    # Strip https://github.com/ prefix and .git suffix
    owner_repo="$(echo "$remote_url" | sed 's|^https://github.com/||;s|\.git$||')"
  fi
fi

# Fallback: if still empty, use the known repo context
if [[ -z "$owner_repo" ]]; then
  echo "Could not determine owner/repo. Provide it as second argument." >&2
  echo "Usage: $0 <job-id> [owner/repo]" >&2
  exit 1
fi

# Parse owner and repo from "owner/repo"
owner="${owner_repo%%/*}"
repo="${owner_repo#*/}"

api_url="/repos/${owner}/${repo}/actions/jobs/${job_id}"
# ---------- fetch job metadata ----------
job_json="$(gh api "$api_url" 2>&1)" || {
  echo "$api_url"
  echo "Failed to fetch job metadata for job $job_id" >&2
  exit 1
}

# Extract key fields using python3 (fallback to basics if python unavailable)
job_name="$(echo "$job_json" | python3 -c "import sys,json; print(json.load(sys.stdin).get('name','(unknown)'))" 2>/dev/null || echo "$job_json" | grep -oP '"name"\s*:\s*"\K[^"]+' || echo "(unknown)")"
job_conclusion="$(echo "$job_json" | python3 -c "import sys,json; print(json.load(sys.stdin).get('conclusion','(unknown)'))" 2>/dev/null || echo "$job_json" | grep -oP '"conclusion"\s*:\s*"\K[^"]+' || echo "(unknown)")"
job_status="$(echo "$job_json" | python3 -c "import sys,json; print(json.load(sys.stdin).get('status','(unknown)'))" 2>/dev/null || echo "$job_json" | grep -oP '"status"\s*:\s*"\K[^"]+' || echo "(unknown)")"

echo "=== Job Details ==="
echo "Job name: $job_name"
echo "Status: $job_status"
echo "Conclusion: $job_conclusion"
echo ""

# ---------- fetch and display steps ----------
steps_json="$(echo "$job_json" | python3 -c "import sys,json; print(json.dumps(json.load(sys.stdin).get('steps',[])))")" 2>/dev/null || echo "[]"

echo "=== Steps ==="
if [[ -n "$steps_json" ]]; then
  echo "$steps_json" | python3 -c "
import sys, json
steps = json.load(sys.stdin)
for s in steps:
    name = s.get('name', '(unnamed)').replace('##[', '').replace(']', '')
    status = s.get('status', '(unknown)')
    conclusion = s.get('conclusion', '(none)')
    number = s.get('number', '?')
    print(f'  Step {number}: {name}  status={status}  conclusion={conclusion}')
"
else
  echo "  (no steps found)"
fi

echo ""

# ---------- fetch and display full log ----------
echo "=== Full Log (last 200 lines, ANSI stripped) ==="
log_output="$(gh api "/repos/${owner}/${repo}/actions/jobs/${job_id}/logs" --allow-escape-sequences 2>/dev/null || echo "")"

if [[ -z "$log_output" ]]; then
  echo "  (failed to fetch log; ensure gh is authenticated and has sufficient scopes)"
else
  # Strip ANSI escape sequences for cleaner terminal output
  clean_log="$(echo "$log_output" | sed 's/\x1b\[[0-9;]*m//g')"
  # Print up to 200 lines to avoid flooding; full log is available in the variable
  echo "$clean_log" | head -n 200
  total_lines="$(echo "$clean_log" | wc -l)"
  if [[ "$total_lines" -gt 200 ]]; then
    echo "... (showing first 200 of $total_lines lines; use \`gh api .../logs\` for full content) ..."
  fi
fi

echo ""
echo "=== Done ==="
echo "Full log raw output is stored in \${log_output} variable if needed for further processing."
