# Checkers: staying logged in to Firebase for an extended period

Research question (from `BOT_TASKS.MD`): *research ways to stay logged in
for an extended period of time. Does this require saving username /
password? Can an expired token be refreshed later on Firebase?*

Status: **research only** — no code was changed for this task. The last
section sketches how the recommended approach would be implemented in
checkers later.

## TL;DR answers

1. **No — saving the username/password is not required, and should not
   be the mechanism.** A successful email/password sign-in already
   returns a long-lived **refresh token** alongside the short-lived ID
   token. Keeping that refresh token (in memory and, optionally, in the
   OS credential store) is enough to mint fresh ID tokens indefinitely.
   The official SDKs' "persist indefinitely until explicit sign out"
   mode works exactly this way.
2. **Yes — an expired ID token can be refreshed later**, at any time,
   as long as the refresh token itself is still valid. The exchange is
   a single documented REST call (`POST
   https://securetoken.googleapis.com/v1/token`), and it is already
   implemented in this repository
   (`FirestoreClient::refresh_session` in `rust/chat_firebase`).
3. **"Extended" has no fixed cap.** Firebase publishes no expiry date
   for refresh tokens: per Google's session-management documentation,
   a refresh token expires only when the user is deleted, the user is
   disabled, a major account change is detected (password/email
   update), the tokens are revoked (including automatically on a
   password reset), or the user signs out on that device. In practice
   that means *indefinitely, until one of those events* — the same
   thing the Firebase JS SDK's default `LOCAL` persistence promises.
4. **Checkers does not do this today.** It keeps only the ID token, in
   memory (`NetConfig.id_token`), and throws the refresh token away,
   so after ~1 hour the user must type the password again — the
   `rust/checkers/README.MD` currently documents exactly that
   ("retyping the password is the rotation"). The fix is small because
   the library half already exists (see "Where checkers stands").

## How Firebase tokens actually work

Every successful sign-in (`signInWithPassword`, `signUp`, anonymous,
custom token, OAuth) returns three things:

| Value | Lifetime | Role |
|---|---|---|
| **ID token** (`idToken`, a JWT) | ~1 hour (`expiresIn` ≈ 3600 s) | Sent as `Authorization: Bearer …` to Firestore. This is the only token the Firestore/security-rules side ever sees. |
| **Refresh token** (`refreshToken`) | Long-lived — no fixed expiry (see below) | Exchanged, offline of any password, for a fresh ID token. **This is the credential to keep.** |
| **API key** (`?key=…`) | Static per project | A public identifier, not a secret (this repo's `FirebaseConfig` docs say the same). It still must match the refresh token's project (see `PROJECT_NUMBER_MISMATCH` below). |

Google's own framing ([Manage Firebase Auth sessions](https://firebase.google.com/docs/auth/admin/manage-sessions)):

> "Firebase Authentication sessions are long lived. Every time a user
> signs in, the user credentials are sent to the Firebase
> Authentication backend and exchanged for a Firebase ID token (a JWT)
> and refresh token. Firebase ID tokens are short lived and last for
> an hour; the refresh token can be used to retrieve new ID tokens.
> Refresh tokens expire only when one of the following occurs:
> the user is deleted; the user is disabled; a major account change
> is detected for the user (password or email address updates)."

The same page adds that the Admin SDK can revoke a user's refresh
tokens explicitly, and that **password resets revoke existing tokens
automatically** (the user is then signed out and must reauthenticate).
On the client, "sign out" in the official SDKs is a *local* act
(discard the persisted session); there is no REST call in this
client's repertoire that revokes a refresh token server-side — that
revocation power sits with the project owner via the Admin SDK, which
is what you want if a device is lost.

### The refresh exchange (already implemented here)

`POST https://securetoken.googleapis.com/v1/token?key=[API_KEY]`,
form-encoded `grant_type=refresh_token&refresh_token=[REFRESH_TOKEN]`,
returns a fresh `id_token`, `expires_in`, `user_id`, `project_id` —
and a `refresh_token` field documented as *"the Firebase Auth refresh
token provided in the request **or a new refresh token**"*. Clients
must therefore **store the returned refresh token, replacing the old
one**, rather than assuming it never changes. ([Firebase Auth REST
reference — "Exchange a refresh token for an ID token"](https://firebase.google.com/docs/reference/rest/auth))

`rust/chat_firebase/src/lib.rs` already does all of this:
`AuthSession { id_token, refresh_token: Option<String>, local_id,
email, expires_in_secs }` (`parse_auth_response` accepts both the
camelCase Identity Toolkit shape and the snake_case Secure Token
shape), and `FirestoreClient::refresh_session(refresh_token)` performs
exactly the POST above. The CLI also exposes it:
`chat_firebase refresh --refresh-token …` (or `$FIREBASE_REFRESH_TOKEN`),
useful for manually verifying a stored refresh token's life.

### Error codes that end a stored session

From the REST reference's refresh-exchange list. The handling column
is the policy this repo's clients should follow:

| Error | Meaning | Handling |
|---|---|---|
| `TOKEN_EXPIRED` | The credential is no longer valid; sign in again | **Terminal for that refresh token**: delete any stored copy, prompt for password sign-in |
| `INVALID_REFRESH_TOKEN` | Malformed/invalid refresh token | Terminal: delete stored copy, prompt sign-in (also what a token cleared by a password reset can surface as) |
| `USER_DISABLED` | Account disabled by an administrator | Terminal: delete stored copy, show message |
| `USER_NOT_FOUND` | User deleted | Terminal: delete stored copy |
| `PROJECT_NUMBER_MISMATCH` | Refresh token belongs to a different project than the API key | Terminal for that key pairing: delete stored copy (or fix the configured project) |
| `MISSING_REFRESH_TOKEN`, `INVALID_GRANT_TYPE` | Client bug | Programming error, not a session state |
| (network/timeout/5xx) | Transient | **Retry later with backoff/throttle** — do not delete the stored token on a network error |

The important distinction: an *expired ID token* is not an error
condition at all — it is the normal, expected state that refresh
exists to fix. Only the codes above (delivered by the refresh call
itself) mean "this long-lived session is really over".

## What the official SDKs do (the model to copy)

The [auth-state persistence documentation](https://firebase.google.com/docs/auth/web/auth-state-persistence)
describes three modes; the concept maps directly onto a desktop app:

| Firebase mode | Meaning | Desktop equivalent |
|---|---|---|
| `LOCAL` (default on web/React Native) | Persisted across restarts "even when the browser window is closed… An explicit sign out is needed to clear that state" | Keep the refresh token in the OS credential store; refresh on startup and before expiry → **"stay logged in"** |
| `SESSION` (web only) | Cleared when the tab/window closes | Keep the refresh token in memory only for the life of the process |
| `NONE` (default for Node.js backend apps) | Memory only, cleared on refresh | Same as above |

Two things worth copying from Google's own discussion there:

- The page explicitly names the shared-device case and suggests a
  **"Remember me" option** so the user can choose whether the session
  persists — i.e. indefinite persistence should be opt-in, not silent.
- On the client, obtaining a fresh ID token on demand is a first-class
  operation (`getIdToken(forceRefresh)` / `getIDTokenForcingRefresh`
  in the SDKs, documented under [Verify ID tokens](https://firebase.google.com/docs/auth/admin/verify-id-tokens));
  the SDK tracks expiry itself. A REST client has to track it
  manually: `obtained_at + expires_in_secs`, which is precisely what
  `chat_firebase_gui` already does.

## Why not just save the password?

You *could* stay logged in by persisting email + password and
re-running `signInWithPassword` whenever the ID token expires. It
works mechanically, but it is strictly worse than keeping the refresh
token:

| | Saved password | Saved refresh token |
|---|---|---|
| What leaks if extracted | The user's actual password — likely reused elsewhere, unlocks password changes and account recovery | A session credential for *this project only*; powerful for Firestore access under the project's rules, but revocable server-side (`revokeRefreshTokens`) without changing the password |
| Survives a password change | No — stored copy silently becomes wrong; and a password reset revokes all refresh tokens anyway, so the user must re-login regardless | No — same revocation; the failure is detected cleanly via the refresh error codes above and the stored copy is deleted |
| Sensitive operations | Re-signing-in resets the "recent login" window every hour, which weakens Firebase's recent-authentication checks for password/email changes | `auth_time` only advances on real sign-ins, so sensitive operations still require a fresh password prompt (`CREDENTIAL_TOO_OLD_LOGIN_AGAIN`) |
| UX | Needs the password field (and its protections) forever | After the one sign-in, password is only re-typed when Firebase revokes the session |

Either way the stored value is a secret that must never be logged,
printed, or written in plaintext; the refresh token is simply the
smaller, scoped, revocable one. **The email address needs no
protection either way** — remembering it to pre-fill the login form is
fine and is not a credential.

Saving the **ID token** is the third option sometimes raised; it buys
nothing for "extended" periods since it dies within the hour
regardless. Don't persist it — on startup, always exchange the refresh
token for a new ID token instead of restoring an old one.

## Where checkers (and this repo) stand today

- **`rust/chat_firebase` (library)** — complete. `AuthSession` carries
  `refresh_token` and `expires_in_secs`; `refresh_session()` performs
  the exchange; error text is extracted without leaking `?key=` URLs.
- **`rust/chat_firebase/gui`** — complete for a long-lived GUI:
  `ActiveSession` freezes `expires_at = obtained_at + expires_in_secs`,
  shows the expiry/countdown on screen, and auto-refreshes in a
  background thread once 15 minutes from expiry (with a 30 s retry
  throttle and a manual refresh button). It keeps the session — and
  the refresh token — **in memory only**: closing the GUI still means
  signing in again next launch.
- **`rust/checkers/app`** — keeps only `session.id_token`
  (`poll_auth` in `src/main.rs` assigns it to `net_config.id_token`
  and the rest of the `AuthSession`, `refresh_token` included, is
  dropped; the CLI `--host/--join --email/--password` path does the
  same). `NetConfig` has no expiry and no refresh token, there is no
  refresh thread, and nothing touches disk. Its README states the
  current contract honestly: sign in again when a host/join fails with
  `PERMISSION_DENIED`/`UNAUTHENTICATED`.
- **Secure-storage precedent** — `docs/ANDROID_SECURE_PASSWORD_STORAGE_PLAN.MD`
  and `rust/openrouter_chat/core/src/secret_store.rs` already store
  per-user secrets in the OS credential store via the `keyring` crate
  family (Windows Credential Manager, Linux kernel keyutils, Android
  Keystore), with errors that never contain secret material. That is
  the proven in-repo pattern for the "remember me" half of this
  feature. Its known gaps, documented there: macOS has no store wired
  up (`is_supported()` is Windows/Android/Linux), and Android inside a
  Godot export still needs `ndk-context` initialization — neither
  blocks the desktop checkers app.

## What checkers actually needs the token for

Checkers' use of Firebase is bursty, which shapes the design:

- The ID token is only presented to Firestore during **signalling**:
  publishing a host offer, polling for the answer, joining, and
  listing open games. Once the WebRTC data channel is up, every move
  travels peer-to-peer and token expiry is irrelevant mid-game.
- The default hosted-game window is **30 minutes** (`--timeout-secs`
  1800). A token minted at sign-in covers that easily *if* hosting
  starts promptly — but nothing stops a user signing in, leaving the
  menu open for 50 minutes, then clicking Host (the publish fails), or
  signing in 45 minutes before hosting and having the host's
  answer-polling cross the 1-hour boundary mid-wait. The joiner's
  answer-polling has the same shape.
- So the token must be **renewed before host/join/list operations and
  while a handshake is in flight**, not continuously. Lazy renewal
  (refresh when an operation is about to run, or on an
  `UNAUTHENTICATED` failure) plus the `chat_firebase_gui`-style
  "refresh at 15 minutes remaining" background check both work; the
  latter also keeps the hosted-games list usable after long idle
  time in the menu.

## Recommendation (for a future implementation task)

1. **Keep the whole session, not just the ID token.** Extend
   checkers' `NetConfig`-equivalent state with `refresh_token`,
   `email`/`local_id`, and the ID token's expiry (`Instant +
   expires_in_secs` is enough in-process; across restarts the expiry
   is meaningless because startup always refreshes first — so no
   `chrono` dependency is needed for this). Populate it in both
   adoption points: `poll_auth` (popup sign-in/up) and the CLI
   sign-in path in `main`. Never `Debug`-print the struct (the
   existing `MenuState` deliberately avoids deriving `Debug` for the
   same reason).
2. **Refresh in the background, reusing the existing patterns.**
   Mirror `chat_firebase_gui`: a `refresh_rx` channel next to the
   existing `auth_rx`/`games_rx`, a check each frame (or before each
   list/host/join) for "≤15 minutes left", a retry throttle (30 s)
   for transient network failures, and adoption of the *returned*
   refresh token (it may rotate). On terminal refresh errors
   (`TOKEN_EXPIRED`, `INVALID_REFRESH_TOKEN`, `USER_DISABLED`,
   `USER_NOT_FOUND`, `PROJECT_NUMBER_MISMATCH`): clear the session,
   show "session expired — please sign in again", and delete any
   stored token. Transient failures keep the stored token and retry.
3. **Cross-restart persistence behind an explicit opt-in**
   ("Remember me" checkbox in the online popup, off by default —
   this changes the README's current "closing the app discards
   everything" promise, so it must be a visible choice, per Google's
   shared-device guidance):
   - Store **only** the refresh token (+ email, uid, project id as
     non-secret context) in the OS credential store, following
     `rust/openrouter_chat/core/src/secret_store.rs` (service =
     something like `checkers_firebase`, user = project id or uid).
     Windows and Linux are covered by the existing store crates;
     platforms without a store (`is_supported() == false`) simply
     behave as today (in-memory session).
   - Never store the password. Never store the ID token.
   - A **Sign out** action appears while signed in: it discards the
     in-memory session and deletes the stored refresh token. (Local
     sign-out only — server-side revocation remains an Admin SDK
     action by the project owner.)
   - On startup, if a stored refresh token exists, exchange it once
     before anything Firestore-bound; on terminal error, delete it
     and show the signed-out state.
4. **CLI parity (cheap):** accept `$FIREBASE_REFRESH_TOKEN` in
   `--host`/`--join` mode the same way `chat_firebase refresh` does —
   refresh once at process start, then the ≤30-minute handshake fits
   comfortably inside the fresh token's hour. The existing
   `--email`/`--password` and `--id-token` options keep working
   unchanged, and a popup sign-in still replaces whatever token the
   CLI supplied.
5. **Update `rust/checkers/README.MD`** when implemented: the
   "retyping the password is the rotation" note and the "password is
   never… written to disk" promise both need revisiting to describe
   the opt-in refresh-token storage accurately.

Verification ideas for that future task (not run here — this task was
research only): a unit test that a refreshed session adopts the
*returned* refresh token and new expiry; a manual, `#[ignore]`d
roundtrip against the real project in the style of
`secret_store_roundtrip` (sign in → refresh → use token → revoke via
password reset → observe terminal error → stored copy deleted); and a
headless run confirming host-after-70-minutes-idle still publishes.

## Sources

Firebase (official documentation):

- [Manage Firebase Auth sessions](https://firebase.google.com/docs/auth/admin/manage-sessions)
  — ID tokens last an hour; refresh tokens expire only on deletion,
  disablement, major account change, or revocation (password resets
  revoke automatically); Admin SDK revocation.
- [Firebase Auth REST API reference](https://firebase.google.com/docs/reference/rest/auth)
  — "Exchange a refresh token for an ID token" (`securetoken.googleapis.com/v1/token`),
  the returned-token-may-change note, and its error codes.
- [Auth state persistence](https://firebase.google.com/docs/auth/web/auth-state-persistence)
  — `LOCAL` (persist until explicit sign-out) vs `SESSION` vs `NONE`,
  and the shared-device / "Remember me" guidance.
- [Verify ID tokens](https://firebase.google.com/docs/auth/admin/verify-id-tokens)
  — client-side `getIdToken(forceRefresh)` as the SDK-level pattern
  for minting a fresh token on demand.

This repository:

- `rust/chat_firebase/src/lib.rs` — `AuthSession`, `parse_auth_response`,
  `FirestoreClient::refresh_session`; `rust/chat_firebase/README.MD`
  §Authentication / §GUI.
- `rust/chat_firebase/gui/src/main.rs` — expiry tracking and the
  15-minute auto-refresh (`ActiveSession`, `check_token_refresh`,
  `start_refresh`); `rust/chat_firebase/gui/README.MD`.
- `rust/checkers/app/src/main.rs` (`poll_auth`, CLI sign-in),
  `rust/checkers/app/src/network.rs` (30-minute host window),
  `rust/checkers/README.MD` §Signing in.
- `rust/openrouter_chat/core/src/secret_store.rs` and
  `docs/ANDROID_SECURE_PASSWORD_STORAGE_PLAN.MD` — OS credential-store
  storage precedent and its platform gaps.
