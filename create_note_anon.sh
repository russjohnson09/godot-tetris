#!/usr/bin/env bash
# create_note_anon.sh — Minimal script: sign in anonymously via curl,
# then create a note via the Firestore REST API. No Rust involved.
set -euo pipefail

if ! command -v curl >/dev/null 2>&1; then
  echo "curl is required but not installed."
  exit 1
fi
if ! command -v python3 >/dev/null 2>&1; then
  echo "python3 is required for JSON parsing but not installed."
  exit 1
fi

# ---- Config (defaults match note_taker defaults) ----
API_KEY="AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM"
PROJECT_ID="russ-8bb71"
DATABASE="(default)"
FIRESTORE="https://firestore.googleapis.com/v1"

API_KEY="${FIREBASE_API_KEY:-$API_KEY}"
PROJECT_ID="${FIREBASE_PROJECT_ID:-$PROJECT_ID}"

TITLE="${1:-my first note}"
CONTENT="${2:-Hello world!}"
NOTE_ID="test-note-1"   # simple document id (sanitized later)

echo "=== 1. Sign in anonymously via Identity Toolkit ==="
SIGNUP_RESPONSE=$(curl -s -X POST \
  -H "Content-Type: application/json" \
  "https://identitytoolkit.googleapis.com/v1/accounts:signUp?key=${API_KEY}" \
  -d '{"returnSecureToken": true}')

echo "Sign-up response (truncated):"
echo "$SIGNUP_RESPONSE" | head -c 300; echo; echo "..."

ID_TOKEN=$(echo "$SIGNUP_RESPONSE" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('idToken',''))")
LOCAL_ID=$(echo "$SIGNUP_RESPONSE" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('localId',''))")

if [ -z "$ID_TOKEN" ] || [ "$ID_TOKEN" = "null" ]; then
  echo "ERROR: failed to get idToken from sign-up response"
  echo "$SIGNUP_RESPONSE"
  exit 1
fi
echo "Got idToken (first 30 chars) and localId: $LOCAL_ID"

# createdAt: current UTC RFC3339 with microsecond precision
CREATED_AT=$(date -u +"%Y-%m-%dT%H:%M:%S.%6NZ")

# Build JSON body for create note using python3 for proper escaping
BODY=$(python3 - "$CONTENT" "$LOCAL_ID" "$CREATED_AT" << 'PY'
import sys, json
content, user_id, created_at = sys.argv[1:4]
body = {
    'fields': {
        'content': {'stringValue': content},
        'userId': {'stringValue': user_id},
        'createdAt': {'timestampValue': created_at}
    }
}
print(json.dumps(body))
PY
)

echo "=== 2. Create note document in Firestore ==="
URL="${FIRESTORE}/projects/${PROJECT_ID}/databases/${DATABASE}/documents/notes?documentId=${NOTE_ID}"

HTTP_CODE=$(curl -s -o /tmp/note_create_response.json -w "%{http_code}" \
  -X POST \
  -H "Authorization: Bearer ${ID_TOKEN}" \
  -H "Content-Type: application/json" \
  -d "$BODY" \
  "$URL")

echo "HTTP status: $HTTP_CODE"
echo "Response:"
cat /tmp/note_create_response.json
echo

if [ "$HTTP_CODE" != "200" ]; then
  echo "FAILED with status $HTTP_CODE"
  echo "Most likely cause: Firestore security rules are not deployed"
  echo "to the target project. Deploy them now:"
  echo "  cd infrastructure_as_code/firebase"
  echo "  ./setup_firestore_rules.sh   # or: firebase deploy --only firestore:rules"
  echo
  echo "After deploying, re-run this script."
  exit 1
fi

echo "SUCCESS: note created with id '$NOTE_ID' for user '$LOCAL_ID'"