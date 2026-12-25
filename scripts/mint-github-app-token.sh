#!/usr/bin/env bash
# Mint a GitHub App installation access token without
# actions/create-github-app-token, so workflow steps can refresh
# mid-step: installation tokens expire 1 hour after minting and the
# devin-* jobs legitimately run for several hours.
#
# Required env:
#   APP_CLIENT_ID     - GitHub App client ID or app ID (JWT "iss")
#   APP_PRIVATE_KEY   - App private key PEM ("\n" escapes are expanded)
#   GITHUB_REPOSITORY - "owner/repo" whose installation to use
# Optional:
#   APP_PERMISSIONS   - JSON object of permissions for the token
#                       (must be a subset of the app's granted permissions);
#                       a permissions JSON string can also be passed as $1.
#                       Keys may use workflow-style hyphens (pull-requests);
#                       they are normalized to the API's snake_case
#                       (pull_requests) before the request.
#
# Usage: scripts/mint-github-app-token.sh ['{"contents":"write",...}']
# Prints the installation token on stdout.
set -euo pipefail

permissions="${1:-${APP_PERMISSIONS:-}}"
if [[ -z "$permissions" ]]; then
  echo "mint-github-app-token: permissions JSON required (arg 1 or APP_PERMISSIONS)" >&2
  exit 1
fi
: "${APP_CLIENT_ID:?set APP_CLIENT_ID}"
: "${APP_PRIVATE_KEY:?set APP_PRIVATE_KEY}"
: "${GITHUB_REPOSITORY:?set GITHUB_REPOSITORY}"

key_file="$(mktemp)"
trap 'rm -f "$key_file"' EXIT
printf '%s' "$APP_PRIVATE_KEY" | sed 's/\\n/\n/g' > "$key_file"
chmod 600 "$key_file"

b64url() { openssl base64 -e -A | tr '+/' '-_' | tr -d '='; }

now="$(date +%s)"
header="$(printf '{"alg":"RS256","typ":"JWT"}' | b64url)"
payload="$(printf '{"iat":%d,"exp":%d,"iss":"%s"}' \
  "$((now - 60))" "$((now + 540))" "$APP_CLIENT_ID" | b64url)"
signature="$(printf '%s.%s' "$header" "$payload" \
  | openssl dgst -sha256 -sign "$key_file" -binary | b64url)"
jwt="${header}.${payload}.${signature}"

api="https://api.github.com"
auth=(
  -H "Authorization: Bearer ${jwt}"
  -H "Accept: application/vnd.github+json"
  -H "X-GitHub-Api-Version: 2022-11-28"
)

# Responses go through a temp file, not a pipe: on 4xx the API's JSON
# error body is echoed to stderr (the only way to see why a mint was
# rejected) while stdout stays clean for the token.
api_call() {
  local resp
  resp="$(mktemp)"
  local code
  code="$(curl -sS -o "$resp" -w '%{http_code}' "${auth[@]}" "$@")"
  if [ "$code" -ge 400 ]; then
    echo "mint-github-app-token: ${api_call_desc:-request} failed (HTTP $code):" >&2
    cat "$resp" >&2
    rm -f "$resp"
    return 1
  fi
  cat "$resp"
  rm -f "$resp"
}

installation_id="$(api_call "${api}/repos/${GITHUB_REPOSITORY}/installation" \
  | jq -r '.id')"

# The API rejects unknown permission names with 422 "permissions requested
# are not granted to this installation"; workflow files spell the key
# pull-requests but the API wants pull_requests.
body="$(jq -n --argjson perms "$permissions" \
  '{permissions: ($perms | with_entries(.key |= gsub("-"; "_")))}')"
api_call_desc="access_tokens"
api_call -X POST \
  -H "Content-Type: application/json" \
  -d "$body" \
  "${api}/app/installations/${installation_id}/access_tokens" | jq -r '.token'
