# chat_firebase — Firestore chat in Rust

A chat client backed by **Cloud Firestore**, modelled on
[`rust/sqlite_chat`](../sqlite_chat/README.MD) (same rooms/messages
shape, same CLI verbs) but talking to Google's HTTPS REST APIs
directly. Rooms are created on first use, messages are listed newest
bounded by `--limit` and printed oldest-first, and — unlike
`sqlite_chat` — listing a room does **not** create it. Alongside the
CLI there is an egui GUI ([`gui/`](gui/README.MD)) with sign-in,
room/message panels, and an on-screen token expiration display with
automatic token rotation 15 minutes before expiry.

The Firebase project it points at by default is the one in
[`IMPLEMENT.MD`](IMPLEMENT.MD) (`russ-8bb71`, database `(default)`).

## Quick start

```sh
# 1. (once, in the Firebase console) enable the database's Auth
#    providers and lock down the security rules — see "Setup" below.

# 2. Sign in (prints an idToken + refreshToken; see "Authentication")
cargo run --manifest-path rust/chat_firebase/Cargo.toml -- \
  sign-in --email you@example.com --password '…'

# 3. Send / read / list rooms
cargo run --manifest-path rust/chat_firebase/Cargo.toml -- \
  send --room general --sender Alice --message "Hello world!"
cargo run --manifest-path rust/chat_firebase/Cargo.toml -- \
  list --room general --limit 20
cargo run --manifest-path rust/chat_firebase/Cargo.toml -- list-rooms
cargo run --manifest-path rust/chat_firebase/Cargo.toml -- show-config
```

Or skip the CLI and open the egui GUI (sign-in form, room list,
scrollable messages, token expiration on screen — see
[`gui/README.MD`](gui/README.MD)):

```sh
cargo run --manifest-path rust/chat_firebase/Cargo.toml -p chat_firebase_gui
```

`cargo test --manifest-path rust/chat_firebase/Cargo.toml` runs the
offline unit tests (config, URL building, document encoding/decoding,
auth-response parsing). No live test runs automatically — the tests
never touch the network or your database.

> **Smoke test left in the database:** during implementation, two
> messages were sent to a room named `smoke-test` from sender
> `chat_firebase` ("hello from chat_firebase smoke test (safe to
> delete)" and a room-already-exists follow-up) to verify the write
> path live. Delete that room/document in the Firebase console if
> unwanted; there is deliberately no delete command yet.

## ⚠️ Security status of the configured project (read first)

At implementation time, **unauthenticated** reads *and writes*
succeeded against this project (no `Authorization` header at all).
That means the deployed Firestore security rules are currently
permissive — the equivalent of Firestore's start-in-test-mode rules
(`allow read, write: if true;`), which are meant for development and
expire automatically. Treat the database as world-readable/writable
until you deploy real rules (example below). Anyone who finds the
project id can read, spam, or delete its data under such rules.

Two related facts, both from `IMPLEMENT.MD`:

- **The `apiKey` is not a secret.** A Firebase web `apiKey` identifies
  the project/app; Google explicitly documents it as safe to embed in
  shipped clients. Authorization is done by the signed-in user's ID
  token together with the security rules. Hardening step (optional,
  in Google Cloud Console → APIs & Services → Credentials): restrict
  the key to the Identity Toolkit and Firestore APIs. Never commit
  passwords, ID tokens, or refresh tokens — those *are* credentials.
- **Identity ≠ display name.** `--sender Alice` is just a string in
  the document, exactly like `sqlite_chat`. When a request *is*
  signed in, the client also stores the Auth uid in `senderId`,
  which security rules can check (`request.resource.data.senderId ==
  request.auth.uid`). Impersonation is otherwise possible for anyone
  who can write.

## Configuration

Built-in defaults come from the `firebaseConfig` object in
`IMPLEMENT.MD`:

| Field | Default | Env override |
|---|---|---|
| `apiKey` | `AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM` | `FIREBASE_API_KEY` |
| `projectId` | `russ-8bb71` | `FIREBASE_PROJECT_ID` |
| `databaseId` | `(default)` | `FIREBASE_DATABASE_ID` (alias `FIRESTORE_DATABASE_ID`) |
| `authDomain` | `russ-8bb71.firebaseapp.com` | `FIREBASE_AUTH_DOMAIN` |
| `storageBucket` | `russ-8bb71.firebasestorage.app` | `FIREBASE_STORAGE_BUCKET` |
| `messagingSenderId` | `773172484876` | `FIREBASE_MESSAGING_SENDER_ID` |
| `appId` | `1:773172484876:web:43c6177745ed1d7a784729` | `FIREBASE_APP_ID` |

CLI flags `--project-id`, `--api-key`, `--database` win over the env
vars, which win over the defaults. `chat_firebase show-config` prints
the resolved values (apiKey shown only as `…last4`).

## Technical implementation

### Why REST, not a Rust Firebase SDK?

There is no official Rust Firebase client SDK comparable to the
JavaScript/Android/iOS ones. The Firestore and Firebase Auth
services are plain HTTPS/JSON APIs, so this project calls them
directly with a blocking `reqwest` client using pure-Rust rustls TLS
(no OpenSSL/native-tls system dependency — the same pattern as
`rust/openrouter_chat/core`). Certificate roots come from the bundled
Mozilla CA set (`webpki-root-certs` via `tls_certs_only`): reqwest's
default `rustls-platform-verifier` backend needs a Gradle-bundled
Kotlin component (AAR) plus JVM init on Android that a stock Godot
export never provides, which broke every Firebase request — sign-in
included — in the board_games APK. Bundled roots keep verification
pure-Rust and identical on every OS. That keeps the dependency set small
and auditable, and every request below is visible in
`src/lib.rs`. The trade-off vs. the official mobile SDKs: no
offline cache, no persisted tokens, and no realtime listener
streams — see "Limitations". (Automatic in-memory token refresh
*is* provided by the GUI; a long-lived library user must call
`refresh_session` itself.)

### Data model

```text
rooms/{roomId}                     { name, createdAt }
rooms/{roomId}/messages/{autoId}   { room, sender, senderId,
                                     message, createdAt, clientCreatedAt }
```

- `roomId` is the *sanitized* room name (see below); the name as
  typed by a user is stored in `name`/`room` fields.
- Message ids are assigned by Firestore (`createDocument` without
  `documentId`), like `sqlite_chat`'s UUIDs.
- `createdAt` is a Firestore `timestampValue` (RFC 3339);
  `clientCreatedAt` stores the same instant as a plain string for
  console readability / fallback parsing.
- A **subcollection per room** (rather than one flat `messages`
  collection filtered by a `room` field) is deliberate: listing a
  room becomes "order by `createdAt` desc, limit N" — a
  single-field query needing **no composite index**. A flat
  `where room == X order by createdAt` query would require creating
  a composite index in the console before it works at all.

Room-name sanitization (`sanitize_room_id` in `src/lib.rs`):
Firestore document ids cannot contain `/`, be `.`/`..`, or match
`__.*__`. `/` becomes `-`, and the reserved shapes get `_`
substitutions. Path segments are then percent-encoded into URLs
(`my room` → `my%20room`). Known collision: `a/b` and `a-b`
sanitize to the same id and therefore the same room.

### Firestore REST calls used

Base: `https://firestore.googleapis.com/v1/projects/{projectId}/databases/{databaseId}/documents`

| Operation | Call | Notes |
|---|---|---|
| Create room | `POST …/documents/rooms?documentId={roomId}` | `409 ALREADY_EXISTS` ⇒ room already there, treated as success |
| Send message | `POST …/documents/rooms/{roomId}/messages` | body `{ "fields": { …typed values… } }` |
| List messages | `POST …/documents/rooms/{roomId}:runQuery` | `structuredQuery`: `from messages`, `orderBy createdAt DESCENDING`, `limit` |
| List rooms | `GET …/documents/rooms?pageSize=100` | first page only (see Limitations) |

Firestore values are typed wrappers — a circle back to JSON that
looks like SQL but isn't:

```jsonc
{ "fields": {
    "room":      { "stringValue": "general" },
    "sender":    { "stringValue": "Alice" },
    "senderId":  { "stringValue": "<auth uid or \"\">" },
    "message":   { "stringValue": "Hello world!" },
    "createdAt": { "timestampValue": "2026-12-14T13:51:56.639231Z" },
    "clientCreatedAt": { "stringValue": "2026-12-14T13:51:56.639231Z" }
} }
```

Responses are `Document` objects (`name` = full resource path,
`fields`, `createTime`, `updateTime`); `runQuery` returns an *array*
of `{ "document": { … } }` entries interleaved with `readTime`
entries that have no `document` — the parser skips those. Errors
come back as `{ "error": { "code": …, "message": "…", "status": "PERMISSION_DENIED" } }`;
the client surfaces `{status}: {message}` (e.g.
`PERMISSION_DENIED: Missing or insufficient permissions.`).

### Authentication

Firestore REST accepts a Firebase **ID token** as
`Authorization: Bearer <idToken>`. ID tokens are minted by the
Identity Toolkit REST API using the public apiKey, and expire after
~1 hour. This project implements:

| CLI command | Endpoint | Body |
|---|---|---|
| `sign-in` | `POST identitytoolkit.googleapis.com/v1/accounts:signInWithPassword?key=…` | `{email, password, returnSecureToken: true}` |
| `sign-up` | `POST …/v1/accounts:signUp?key=…` | same |
| `sign-in-anonymous` | `POST …/v1/accounts:signUp?key=…` | `{returnSecureToken: true}` (verified live: the Anonymous provider is enabled on this project) |
| account linking | `POST …/v1/accounts:update?key=…` | `{idToken, email, password, returnSecureToken: true}` — `FirestoreClient::link_email_password` upgrades an anonymous account in place (same `localId`); the Godot `FirebaseAuth` node exposes it as `link_account` |
| `refresh` | `POST securetoken.googleapis.com/v1/token?key=…` | form `grant_type=refresh_token&refresh_token=…` |

Any of these also covers tokens minted elsewhere: sign in with
**Google SSO** in a web page using `authDomain` and the Firebase JS
SDK, copy the ID token, and pass it via `--id-token` /
`$FIREBASE_ID_TOKEN`. A native Google-OAuth browser flow inside this
CLI is *not* implemented (it needs an OAuth client + loopback
redirect dance on top of Firebase's `signInWithIdp`); the
externally-minted-token path works today and is how the official
SDKs ultimately feed the same REST endpoints.

Tokens in a one-shot CLI: each process is independent, so either
(a) pass `--id-token`/`$FIREBASE_ID_TOKEN` (from
`sign-in --token-only`, which prints just the token for
`export FIREBASE_ID_TOKEN=$(…)`), or (b) pass
`--email`/`--password` (or `$FIREBASE_EMAIL`/`$FIREBASE_PASSWORD`)
to a data command and it signs in for that process only. Prefer env
vars over argv so secrets don't land in shell history / `ps` output.
Treat printed tokens as secrets; the refresh token is the
long-lived credential and is printed only by the sign-in commands.

### Setup (Firebase console, once)

1. **Firestore**: a database already exists for this project
   (the `(default)` database). Nothing to create for code — rooms
   and messages documents appear on first send.
2. **Authentication → Sign-in method**: enable *Email/password* and
   (for `sign-in-anonymous`) *Anonymous*. Create your user under
   *Authentication → Users* or with `sign-up`.
3. **Firestore → Rules**: deploy rules that require auth, e.g.:

   ```javascript
   rules_version = '2';
   service cloud.firestore {
     match /databases/{database}/documents {
       match /rooms/{roomId} {
         allow read: if request.auth != null;
         allow create: if request.auth != null
           && request.resource.data.keys().hasOnly(['name', 'createdAt'])
           && request.resource.data.name is string
           && request.resource.data.name.size() > 0
           && request.resource.data.name.size() <= 100;
         allow update, delete: if false;
         match /messages/{messageId} {
           allow read: if request.auth != null;
           allow create: if request.auth != null
             && request.resource.data.keys().hasOnly(
                  ['room', 'sender', 'senderId', 'message', 'createdAt', 'clientCreatedAt'])
             && request.resource.data.senderId == request.auth.uid
             && request.resource.data.message is string
             && request.resource.data.message.size() > 0
             && request.resource.data.message.size() <= 4000;
           allow update, delete: if false;
         }
       }
       match /{document=**} { allow read, write: if false; }
     }
   }
   ```

   With rules like these, unauthenticated `send`/`list` fail with
   `PERMISSION_DENIED` — which is the point. (`sender` remains a
   free-form display name; constrain it via a profile document if
   you ever need it to be trustworthy, and validate `room` too.)

### Library use

The CLI is a thin shell over `src/lib.rs` (`FirestoreClient`,
shaped like `sqlite_chat`'s `ChatStore`):

```rust
use chat_firebase::{FirebaseConfig, FirestoreClient};

let mut client = FirestoreClient::new(FirebaseConfig::from_env())?;
let session = client.sign_in_with_email("you@example.com", "…")?; // or with_id_token(...)
let sent = client.send_message("general", "Alice", "Hello!")?;
let recent = client.list_messages("general", 20)?; // oldest first
let rooms = client.list_rooms()?;
# Ok::<(), anyhow::Error>(())
```

## GUI (`chat_firebase_gui`)

[`gui/`](gui/README.MD) is a windowed egui front end over the same
library: email/password sign-in and sign-up, anonymous sign-in, room
list with enter/create, a scrollable message view that polls the
current room every 5 seconds, and a message composer. Because the
GUI is a long-lived process (unlike the one-shot CLI), it also
handles the token lifetime problem end to end:

- the header always shows `Token expires at HH:MM:SS UTC — … remaining`
  (orange inside the last 15 minutes, red once expired);
- when the remaining lifetime reaches **15 minutes**, the GUI
  exchanges the stored refresh token for a fresh ID token in the
  background (`refresh_session`) and adopts the new expiry — a
  manual **⟳ Refresh token** button does the same on demand.

See [`gui/README.MD`](gui/README.MD) for build/run instructions,
system-library requirements, and the rotation details. The CLI is
unchanged; the two front ends are independent clients.

## Commands reference

```sh
chat_firebase show-config
chat_firebase sign-in       --email E --password P [--token-only]
chat_firebase sign-up       --email E --password P [--token-only]
chat_firebase sign-in-anonymous [--token-only]
chat_firebase refresh       --refresh-token R [--token-only]   # or $FIREBASE_REFRESH_TOKEN
chat_firebase create-room   --room general
chat_firebase send          --room general --sender Alice --message "hi"
chat_firebase list          --room general --limit 20          # oldest first
chat_firebase list-rooms
```

Global flags (before the subcommand): `--project-id`, `--api-key`,
`--database`, `--id-token` (`$FIREBASE_ID_TOKEN`), `--email`
(`$FIREBASE_EMAIL`), `--password` (`$FIREBASE_PASSWORD`).

Common failures:

| Error surfaced | Meaning |
|---|---|
| `PERMISSION_DENIED: Missing or insufficient permissions.` | No/invalid token for the deployed rules, or rules deny the write — sign in, or check rules |
| `UNAUTHENTICATED: …` | ID token expired (~1 h): `refresh` with the refresh token, or sign in again |
| `INVALID_LOGIN_CREDENTIALS` / `EMAIL_NOT_FOUND` | Wrong email/password (enumeration protection may collapse these into one) |
| `EMAIL_EXISTS` | `sign-up` for an account that already exists — use `sign-in` |
| `OPERATION_NOT_ALLOWED` | That sign-in provider isn't enabled in the console |
| `ALREADY_EXISTS` on message create | Shouldn't happen (ids are server-assigned); on room create it's handled as success |

## Limitations / not implemented

- **No realtime updates.** The official SDKs stream changes
  (`documents.listen` / onSnapshot); this client polls via
  `runQuery` per invocation. A `--watch` polling loop or the raw
  `listen` stream would be the next step.
- **No offline cache / persistence.** Tokens are not stored (by
  design, see above); messages are not queued offline.
- **`list-rooms` returns the first page only** (100 rooms, no
  `nextPageToken` following). `list` is bounded by `--limit`.
- **No edit/delete** of messages or rooms.
- **No Google SSO flow in the CLI** (use an externally minted ID
  token, above). No phone/MFA/custom-token auth.
- **No auto-refresh in the library/CLI:** a long-lived process must
  call `refresh_session` itself when it sees `UNAUTHENTICATED`. (The
  GUI does this for you: it rotates the token automatically once
  15 minutes from expiry — see "GUI" above.)
- Billing/quota: Firestore charges per document read/write and
  storage; a chatty polling client should stay on the free
  Spark-plan allowances or watch usage — see links below.

## References

- Firestore REST API — documents (create/list/runQuery):
  <https://firebase.google.com/docs/firestore/reference/rest/v1/projects.databases.documents>
  · `createDocument`:
  <https://firebase.google.com/docs/firestore/reference/rest/v1/projects.databases.documents/createDocument>
  · `runQuery`:
  <https://firebase.google.com/docs/firestore/reference/rest/v1/projects.databases.documents/runQuery>
  · `StructuredQuery`:
  <https://firebase.google.com/docs/firestore/reference/rest/v1/StructuredQuery>
- Firebase Authentication (email/password, console setup):
  <https://firebase.google.com/docs/auth/web/password-auth>
- Identity Toolkit REST API (`accounts:signUp`,
  `accounts:signInWithPassword`, token refresh via Secure Token):
  <https://developers.google.com/identity/toolkit/rest/v1/accounts>
- Security rules reference & test-mode warning:
  <https://firebase.google.com/docs/firestore/security/get-started>
- Pricing: <https://firebase.google.com/pricing>
- Sibling local-file implementation this mirrors:
  [`rust/sqlite_chat`](../sqlite_chat/README.MD)
