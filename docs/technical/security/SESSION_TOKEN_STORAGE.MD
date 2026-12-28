# Session Token Storage Security

How the Godot projects persist the Firebase session, what is and is
not protected, the residual risk, and why the current design is
considered acceptable. Code: `godot/board_games_godot3/rust/src/firebase_auth.rs`
(the `FirebaseAuth` node), `rust/secure_password_store/core/src/lib.rs`
(the OS-store wrapper), `rust/chat_firebase/src/lib.rs` (the REST
client).

## What is stored

Only two values, under the shared secure-store service
`godot_firebase` (deliberately **not** per-game, so one sign-in
covers every project that instances a `FirebaseAuth` node):

| Entry | Contents | Secret? |
|---|---|---|
| `firebase_refresh_token` | Firebase Secure Token refresh token | Yes — long-lived credential |
| `firebase_email` | Signed-in email address | No — display context only |

Never stored: the account password, the ~1-hour Firebase **ID
token** (minted in memory and refreshed in the background), or any
other credential.

## Where it lives, per platform

All access goes through `secure_password_store_core`, which uses
the OS-native credential store via `keyring-core`:

- **Windows** — Windows Credential Manager
  (`windows-native-keyring-store`), i.e. a DPAPI-protected generic
  credential (`LegacyGeneric:target=firebase_refresh_token.godot_firebase`,
  visible via `cmdkey /list`; the *value* is not).
- **Android** — SharedPreferences encrypted with an Android
  Keystore key (`android-native-keyring-store`). The extension
  lazily initializes `ndk-context` itself
  (`godot/board_games_godot3/rust/src/firebase_auth/android_context_init.rs`,
  "Option A" of `rust/secure_password_store/ANDROID_SETUP.MD`),
  so a stock Godot export needs no Java/Kotlin plugin.
- **Linux** — freedesktop **Secret Service** via
  `zbus-secret-service-keyring-store` (gnome-keyring on GNOME,
  KWallet on KDE): secrets persist across reboots, encrypted at
  rest, and are unlocked by the user's login session — comparable
  to Credential Manager on Windows. The store is probed once at
  first use; when no secret-service daemon answers (headless
  installs, minimal DEs, CI), it falls back to the kernel
  **keyutils** keyring (`linux-keyutils-keyring-store`), which is
  memory-only and lost on reboot — strictly more secure at the
  cost of requiring sign-in each boot.

If the store is unavailable on a platform, calls degrade to errors
and the app simply starts signed-out each launch — never a crash,
never a plaintext fallback.

## The Windows analysis (and the honest caveat)

DPAPI / Credential Manager encrypts the secret against the Windows
user account: other users on the machine cannot read it, and it is
not recoverable as plaintext from the disk (cold-boot / offline
attack resistant).

**The caveat:** DPAPI does *not* isolate per application. Any
process running **as the same logged-in user** can read the
credential back. Infostealer malware running in the user's session
can therefore exfiltrate the refresh token — which can mint fresh
ID tokens until it is revoked or expires (Firebase refresh tokens
are long-lived).

This is not a defect of this implementation; it is a property of
the platform's baseline secret store.

## How that compares to other apps

- **Chrome/Edge** — had exactly this problem: cookies/passwords
  were DPAPI-protected, which infostealers abused. Starting with
  Chrome 127 (July 2024), Google introduced **App-Bound Encryption**:
  a privileged, Google-signed elevation service (`elevation_service`)
  validates the caller's binary identity/install path before
  decrypting, binding secrets to the app rather than just the user.
  Edge shipped an equivalent. This is the strongest protection
  available on Windows today — and it is **not available to
  third-party apps**: it requires shipping a signed service
  component, which is why Electron/Chromium embeds cannot use it.
- **Slack, Discord, VS Code, Spotify, and essentially every
  Electron app** — `safeStorage` on Windows is plain DPAPI.
  Electron's own documentation states content "is protected from
  other users on the same machine, but not from other apps running
  in the same userspace." A maintainer confirmed it protects
  content "the exact same amount as every major browser's cookie
  store" (i.e. the pre-App-Bound level).
- **This project** — Windows Credential Manager → DPAPI, the same
  tier as Slack/Discord. On Android it is arguably *better* than
  typical: Keystore-backed encryption with per-item keys.

So the board_games app is at **parity with the mainstream desktop
app baseline**. The only apps with meaningfully stronger Windows
protection are the browser vendors themselves.

## Why this is considered acceptable here

1. **Asset value is bounded.** A stolen refresh token grants access
   only to this Firebase project's data — Firestore game sessions
   and hosted-game lists for this app. No payment instruments, no
   email access, no other accounts.
2. **Parity with comparable apps.** Every non-browser desktop app
   (Slack, Discord, etc.) has the identical exposure; matching the
   platform baseline is reasonable for a game client.
3. **Blast-radius mitigations already in place:**
   - Password and short-lived ID token are never written to disk.
   - The token is never logged or printed.
   - Sign-out deletes the stored credential.
   - A refresh token Firebase rejects as terminal
     (`TOKEN_EXPIRED`, `INVALID_REFRESH_TOKEN`, `USER_DISABLED`,
     `USER_NOT_FOUND`, `PROJECT_NUMBER_MISMATCH` — see
     `chat_firebase::refresh_token_error_is_terminal`) is deleted
     automatically.
4. **Platform coverage.** Android (the primary target for
     board_games) uses Keystore-backed storage, which is stronger
     than the Windows story.

## Options if this is ever revisited

In increasing order of effort:

1. **Reduce persistence** — don't store the refresh token at all
   (sign in each launch), or shorten session lifetime. Cheapest
   real risk reduction; costs convenience.
2. **TPM / non-exportable CNG key** — seal the token with a
   Platform Key Storage Provider key. Marginal gain: same-user
   malware can still *use* the key unless authorization (PIN /
   Windows Hello) is required, which is awkward UX.
3. **DPAPI with UI prompt** — `CryptProtectData` consent dialog on
   access. Genuine protection, bad UX (prompt every launch).
4. **App-Bound-style privileged service** — replicate Chrome's
   model with a small signed Windows service brokering
   decryption. Real protection, wildly disproportionate for a
   board game.

The Chrome-style fix is the ideal end-state if the threat model
ever justifies it; it is intentionally deferred — the current
Credential Manager storage is the correct baseline today.
