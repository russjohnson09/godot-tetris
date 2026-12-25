#!/usr/bin/env bash
# One-time setup for stable Android release signing of the board_games
# APK (see docs/GITHUB_ACTIONS.MD "Android APK signing and versioning").
#
# Generates keys/board-games.keystore with a random password, keeps the
# password and a base64 copy next to it, validates the pair, and prints
# the remaining manual steps (GitHub secrets + Godot editor settings).
#
# keys/ is gitignored -- the keystore is a signing secret. Losing it
# means no app can ever update-install again; back it up somewhere safe.
#
# Idempotent: re-running re-validates and refreshes the .b64, but never
# regenerates an existing keystore (that would change the signature and
# break updates). Delete keys/board-games.keystore* to start over.
#
# Where the outputs go:
#   - CI:  the three GitHub Actions secrets ANDROID_KEYSTORE_BASE64
#          (contents of board-games.keystore.b64), ANDROID_KEYSTORE_PASSWORD
#          (contents of keystore-password.txt) and ANDROID_KEY_ALIAS
#          ("boardgames"), consumed by build-board-games-android.yml.
#   - Local exports: Godot has NO editor-settings field for the release
#          keystore (only debug has one), so signing is configured via
#          the GODOT_ANDROID_KEYSTORE_RELEASE_{PATH,USER,PASSWORD}
#          environment variables -- see docs/GITHUB_ACTIONS.MD.
set -euo pipefail
cd "$(dirname "$0")/.."

KEYS_DIR="keys"
KEYSTORE="$KEYS_DIR/board-games.keystore"
PASSWORD_FILE="$KEYS_DIR/keystore-password.txt"
B64_FILE="$KEYS_DIR/board-games.keystore.b64"
ALIAS="boardgames"
DNAME="CN=Board Games,O=russjohnson09,C=US"
VALIDITY_DAYS=10950 # ~30 years

mkdir -p "$KEYS_DIR"
chmod 700 "$KEYS_DIR"

if [[ -f "$KEYSTORE" ]]; then
  if [[ ! -f "$PASSWORD_FILE" ]]; then
    echo "error: $KEYSTORE exists but $PASSWORD_FILE is missing." >&2
    echo "The password cannot be recovered; delete the keystore files to regenerate." >&2
    exit 1
  fi
  PASSWORD="$(cat "$PASSWORD_FILE")"
  echo "Existing keystore found; re-validating."
else
  # Alphanumeric only: avoids quoting/escaping pitfalls in secrets and
  # editor settings.
  PASSWORD="$(openssl rand -base64 48 | tr -dc 'A-Za-z0-9' | head -c 24)"
  keytool -genkeypair \
    -keystore "$KEYSTORE" \
    -alias "$ALIAS" \
    -keyalg RSA -keysize 2048 \
    -validity "$VALIDITY_DAYS" \
    -dname "$DNAME" \
    -storepass "$PASSWORD" \
    -keypass "$PASSWORD"
  printf '%s\n' "$PASSWORD" > "$PASSWORD_FILE"
  chmod 600 "$PASSWORD_FILE" "$KEYSTORE"
  echo "Generated $KEYSTORE (alias: $ALIAS)"
fi

# Refresh the base64 copy CI needs and prove the pair still works.
base64 -w0 "$KEYSTORE" > "$B64_FILE"
keytool -list -keystore "$KEYSTORE" -storepass "$PASSWORD" -alias "$ALIAS" > /dev/null

echo
echo "Keystore:  $KEYSTORE"
echo "Password:  $PASSWORD_FILE"
echo "Base64:    $B64_FILE"
echo
echo "Remaining manual steps:"
echo "1. Back up $KEYSTORE and $PASSWORD_FILE somewhere safe (outside this repo)."
echo "2. Add GitHub Actions secrets (Settings -> Secrets and variables -> Actions):"
echo "   - ANDROID_KEYSTORE_BASE64 = contents of $B64_FILE"
echo "   - ANDROID_KEYSTORE_PASSWORD = contents of $PASSWORD_FILE"
echo "   - ANDROID_KEY_ALIAS         = $ALIAS"
echo "3. Local exports: Godot has no editor-settings field for the release"
echo "   keystore; set these user environment variables instead (then restart"
echo "   the editor so it inherits them):"
echo "   GODOT_ANDROID_KEYSTORE_RELEASE_PATH    = $(cd "$KEYS_DIR" && pwd -W 2>/dev/null || cd "$KEYS_DIR" && pwd)/$(basename "$KEYSTORE")"
echo "   GODOT_ANDROID_KEYSTORE_RELEASE_USER    = $ALIAS"
echo "   GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD = (contents of $PASSWORD_FILE)"
