#!/usr/bin/env bash
# validate-commit-message.sh — enforce conventional-commit subjects.
#
# Usage:
#   scripts/validate-commit-message.sh "feat: add thing"
#   echo "feat: add thing" | scripts/validate-commit-message.sh
#
# Exit 0 when the subject is conventional (or an exempt merge/revert
# commit), 1 otherwise. Used by .githooks/commit-msg locally and by
# .github/workflows/commit-messages.yml on PRs.
set -euo pipefail

msg="${1:-$(cat)}"

# Merge and revert commits carry generated subjects with no conventional
# prefix by design.
if [[ "$msg" == Merge\ * || "$msg" == Revert\ * ]]; then
    exit 0
fi

# type(scope)!: subject -- type is one of the conventional set, scope and
# the breaking-change marker are optional, subject must be non-empty.
# The pattern lives in a variable: an unquoted ')' inside [[ =~ ]]
# terminates the conditional expression early (bash parser quirk).
conventional='^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([^)]+\))?(!)?: .+'
if [[ ! "$msg" =~ $conventional ]]; then
    echo "error: non-conventional commit subject: $msg" >&2
    echo "expected: <type>(<scope>)!: <description> where type is one of" >&2
    echo "  feat fix docs style refactor perf test build ci chore revert" >&2
    exit 1
fi
