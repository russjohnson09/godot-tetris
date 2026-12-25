# note_taker — Firestore-backed notes in Rust

A note-taking client backed by **Cloud Firestore**, using Firebase Auth
for user identification. Notes are stored in a collection called
`notes` where each note document contains the user's content and
metadata. Users can only see their own notes (enforced by security
rules).

The Firebase project it points at by default is the one in
[IMPLEMENT.MD](IMPLEMENT.MD) (`russ-8bb71`, database `(default)`).

## Quick start

This crate can be used as a library or via its CLI:

```sh
# Run with default config (prints resolved values, then exits)
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -- show-config

# Send a note from the signed-in user
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -- \
  create --note "my first note" --content "Hello world!"

# List notes owned by the signed-in user
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -- \
  list --limit 20

# Get a specific note
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -- \
  get --note-id my-note-title
```

Or use the library API directly:

```rust
use note_taker::{FirebaseConfig, FirestoreClient};

let config = FirebaseConfig::default();
let mut client = FirestoreClient::new(config)?
    .with_id_token("id_token_from_auth")
    .with_user_id("user_uid_from_auth");

let note = client.create_note("my-note-title", "Hello Firestore!")?;
println!("Created note '{}': {}", note.id, note.content);

// List notes newest-first
let notes = client.list_notes(20, Some("user_uid_from_auth"))?;
for n in &notes {
    println!("  {} - {}", n.created_at, n.content);
}
```

### GUI

A windowed egui GUI built on the same pattern as
`rust/chat_firebase/gui` (`eframe`/`egui`) wraps this library: sign in
with Firebase Auth (email/password or anonymous), create notes, read
them back, and see the ID-token expiration time/countdown on screen
with automatic rotation 15 minutes before expiry. It runs as its own
binary (`note_taker_gui`) under `gui/` and is a standalone workspace
member together with this library.

Anonymous sessions can be upgraded in place — while signed in
anonymously, provide an email and password and click **"🔗 Link account"**.
The original uid is kept (note ownership stays intact) and the linked
account becomes persistent. The refresh token is persisted under
`session/refresh_token` (gitignored) and reused automatically on
startup.

Run it from the repo root:

```sh
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker_gui        # egui window
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker_gui -- --check   # print resolved config; exit 1 if invalid
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker_gui -- --help   # usage
```

See the "GUI" section below in this README for build/run
instructions, system-library requirements, and the rotation details.
The GUI is an independent client of the same library as the CLI.

## Building and running

On Linux the GUI needs the windowing/GL development libraries eframe's
winit/wgpu backend links against. These are the same packages
`../../build-scripts/Dockerfile` installs for the repo's ggez apps:

```sh
sudo apt install libx11-dev libxext-dev libxrandr-dev \
  libxcursor-dev libxfixes-dev libxi-dev libxinerama-dev \
  libxkbcommon-dev libwayland-dev wayland-protocols \
  libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev libxkbcommon-x11-0
```

(`libxkbcommon-x11-0` is the runtime library winit loads on X11; the
`-dev` packages alone are not enough — without it the process panics
with `Library libxkbcommon-x11.so could not be loaded` the moment the
window is created.)

On Windows nothing extra is needed beyond the usual Rust MSVC toolchain
(the REST calls use pure-Rust rustls TLS from the library).

`eframe` 0.38 requires a recent Rust (its crate `rust-version` is
1.95); `cargo` will tell you if the toolchain is too old.

## Configuration

Built-in defaults come from the `firebaseConfig` object in
[IMPLEMENT.MD](IMPLEMENT.MD):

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
vars, which win over the defaults. `note_taker show-config` prints the
resolved values (apiKey shown only as `…last4`).

## Technical implementation

### Data model

Notes are stored in a Firestore collection called `notes`:

```text
notes/{noteId}   { userId, content, createdAt, updatedAt }
```

- `userId`: Firebase Auth user ID (string). Used to enforce ownership
  via security rules.
- `content`: Note content (string).
- `createdAt`: Timestamp in RFC 3339 format.
- `updatedAt`: Optional timestamp for updates.

### Firestore REST calls used

| Operation | Call | Notes |
|---|---|---|
| Create note | `POST …/documents/notes?documentId={noteId}` | Sanitized note id. `409 ALREADY_EXISTS` ⇒ note already there. |
| Get note | `GET …/documents/notes/{noteId}` | Returns document data. |
| List notes | `POST …/documents:runQuery` | Bare `orderBy createdAt DESCENDING, limit N` (no `where` clause). Client-side filtering. |
| Update note | `PATCH …/documents/notes/{noteId}` | Updates `content` and `updatedAt` fields. |

### Authentication

Firestore REST accepts a Firebase **ID token** as
`Authorization: Bearer <idToken>`. ID tokens are minted by the
Identity Toolkit REST API using the public apiKey, and expire after
~1 hour.

Supported sign-in methods:

| Method | Endpoint | Notes |
|---|---|---|
| Anonymous | `accounts:signUp?returnSecureToken=true` | Fresh anonymous user; default on first startup. |
| Email/password | `accounts:signInWithPassword` / `accounts:signUp` | User can link from anonymous sign-in. |

- Tokens expire after ~1 hour. The GUI/long-lived process must call
  `refresh_session` itself when it sees `UNAUTHENTICATED` — a long-lived
  library user must call `refresh_session` themselves.
- Treat printed tokens as secrets; the refresh token is the long-lived
  credential and should be stored securely.

### Linking anonymous accounts to email/password

An anonymous sign-in is a *placeholder* account. To upgrade it to a
persistent account, link it via the Identity Toolkit `accounts:signUp`
endpoint, passing the anonymous user's `idToken` in the body along with
the new email and password (this is the supported flow since email
enumeration protection was enabled by default in Sep 2023). The `uid`
stays the same after linking, so all notes created before the link
keep the same owner.

```rust
use note_taker::{FirebaseConfig, FirestoreClient};

let mut client = FirestoreClient::new(FirebaseConfig::from_env())?
    .with_id_token("id_token_from_anonymous_sign_in")?;
// Or use client.sign_in_anonymously() first if no id token yet.

let session = client.link_with_email_password("user@example.com", "secret")?;
// session.local_id == original anonymous uid; all notes stay owned by it.
```

If no id token is set, the method first signs in anonymously, then links.

### Setup (Firebase console, once)

1. **Firestore**: a database already exists for this project
   (`(default)` database). Nothing to create for code — notes and
   metadata documents appear on first write.
2. **Authentication → Sign-in method**: enable *Anonymous* and
   *Email/password*. Create your user under *Authentication → Users* or
   with the `sign-up` CLI command.
3. **Firestore → Rules**: deploy the rules stored in the repository:

   ```bash
   firebase deploy --only firestore:rules
   ```

   The rules themselves live at:

   ```
   infrastructure_as_code/firebase/firestore.rules
   ```

   and contain the standard rules so that only signed-in
   users can read or write any notes.



### Library use

```rust
use note_taker::{FirebaseConfig, FirestoreClient};

let mut client = FirestoreClient::new(FirebaseConfig::from_env())?
    .with_id_token("$FIREBASE_ID_TOKEN")?
    .with_user_id("$FIREBASE_USER_ID");

// Create a note
client.create_note("my-note-title", "Hello Firestore!")?;

// List notes newest-first
let notes = client.list_notes(20, Some("$FIREBASE_USER_ID"))?;

# Ok::<(), anyhow::Error>(())
```

## Commands reference

```sh
note_taker show-config         # Print resolved config values
note_taker create --note TITLE --content TEXT   # Create a note
note_taker get --note-id NOTE_ID                # Get a note
note_taker list --limit N                       # List notes (newest first)
note_taker refresh --refresh-token R            # Refresh ID token

> **Important:** `create` requires a prior sign-in session (via the GUI or an `--id-token`). It does not sign in automatically. Run `note_taker_gui` and click "Sign in anonymously" first, then `create` will work.
```

Global flags (before the subcommand): `--project-id`, `--api-key`,
`--database`, `--id-token` (`$FIREBASE_ID_TOKEN`), `--user-id`
(`$FIREBASE_USER_ID`), `--email` (`$FIREBASE_EMAIL`),
`--password` (`$FIREBASE_PASSWORD`).

Common failures:

| Error surfaced | Meaning |
|---|---|
| `PERMISSION_DENIED: Missing or insufficient permissions.` | No/invalid token for the deployed rules, or rules deny the write — sign in, or check rules |
| `ALREADY_EXISTS` on note create | Note id already exists (pick another title) |
| `UNAUTHENTICATED: …` | ID token expired (~1 h): refresh with the refresh token, or sign in again |
| `INVALID_ARGUMENT` | Required fields missing or invalid note title |

## Firestore security rules (infrastructure_as_code)

Firestore security rules are tracked in the repository under:

```
infrastructure_as_code/firebase/firestore.rules
```

Because multiple projects share the same Firestore database, the rules
are **not** embedded inline in this crate's README — they live in one
central place and are deployed once to the target project.

### Deploying the rules

```bash
cd infrastructure_as_code/firebase
firebase deploy --only firestore:rules
```

This deploys `firestore.rules` to the active Firebase project. If you
have multiple projects that all point at the same Firestore database,
you only need to deploy to one project — the rules are attached to the
database itself (they match `databases/{database}`).

### Custom databases

If you use a database ID other than `(default)`, configure it in
`firebase.json` (in your project directory) alongside this rules file:

```json
{
  "firestore": [
    {
      "database": "(default)",
      "rules": "../../infrastructure_as_code/firebase/firestore.rules"
    },
    {
      "database": "mydb",
      "rules": "../../infrastructure_as_code/firebase/firestore.rules"
    }
  ]
}
```

Then deploy per-database:

```bash
# All configured databases
firebase deploy --only firestore:rules

# One specific database only
firebase deploy --only firestore:mydb
```

The rules match `match /databases/{database}/documents` so they apply
to whichever database ID you target.

### Automated setup script

You can automate login and rule deployment with the script in this directory:

```bash
cd infrastructure_as_code/firebase
./setup_firestore_rules.sh
```

Make sure you have the **Firebase CLI** installed (`npm install -g firebase-tools`) and are logged into your Firebase account via `firebase login`. The script runs `firebase login` and then deploys only the Firestore rules:

```bash
cd infrastructure_as_code/firebase
./setup_firestore_rules.sh
```

It does **not** modify any Rust code — just handles auth and deploys `infrastructure_as_code/firebase/firestore.rules`.

### Why rules matter

Without these rules deployed, Firestore rejects unauthenticated calls
with `PERMISSION_DENIED`. Sign in (anonymously or via email/password)
first, then create and read your own notes.

## Limitations / not implemented

- **No offline cache / persistence.** Tokens and messages are not stored (by design, see above).
- **No edit/delete** of notes (update is supported; delete not yet).
- **`list` bounded by `--limit`** — no pagination beyond a single page.
- **No realtime updates.** The client polls via `runQuery` per invocation.
- **Client-side filtering only.** Listing a note collection without a user ID returns all notes; filtering by `userId` happens client-side (to avoid composite index requirements).

## References

- Firestore REST API — documents (`createDocument`, `getDocument`,
  `runQuery`):
  <https://firebase.google.com/docs/firestore/reference/rest/v1/projects.databases.documents>
- Firebase Authentication (email/password, console setup):
  <https://firebase.google.com/docs/auth/web/password-auth>
- Identity Toolkit REST API (`accounts:signUp`,
  `accounts:signInWithPassword`, token refresh via Secure Token):
  <https://developers.google.com/identity/toolkit/rest/v1/accounts>
- Security rules reference & test-mode warning:
  <https://firebase.google.com/docs/firestore/security/get-started>
- Pricing: <https://firebase.google.com/pricing>
- Sibling implementations this mirrors:
  [`rust/chat_firebase`](../chat_firebase/README.MD),
  [`rust/webrtc_firebase`](../webrtc_firebase/README.MD),
  [`rust/chat_firebase/gui`](../chat_firebase/gui/README.MD)