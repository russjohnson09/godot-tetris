#!/usr/bin/env bash
# infrastructure_as_code/firebase/setup_firestore_rules.sh
#
# Automates Firebase login + deployment of Firestore security rules.
#
# Usage (from repo root):
#   cd infrastructure_as_code/firebase
#   ./setup_firestore_rules.sh
#
# What it does:
#   1. Verifies the Firebase CLI is installed.
#   2. Verifies firebase.json exists in this directory.
#   3. Runs `firebase login` (interactive browser flow).
#   4. Runs `firebase deploy --only firestore:rules`.
#
# What it does NOT do:
#   - It does not modify any source code.
#   - It does not create your Firebase project or database.

set -euo pipefail

# Change to the directory where this script lives
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

if ! command -v firebase &> /dev/null; then
    echo "Error: Firebase CLI (firebase) is not installed."
    echo "Install it with: npm install -g firebase-tools"
    exit 1
fi

if [[ ! -f "firebase.json" ]]; then
    echo "Error: firebase.json not found in $(pwd)."
    echo "Initialize a Firebase project first (e.g., firebase init)."
    exit 1
fi

echo "--- Setting up Firestore security rules ---"
echo ""

echo "[1/2] Running firebase login (opens browser)..."
firebase login

echo ""
echo "[2/2] Deploying Firestore security rules..."
firebase deploy --only firestore:rules

echo ""
echo "✅ Firestore rules deployed successfully."
echo "You can now create notes via the CLI or GUI."
