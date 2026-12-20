# note_taker — Firestore-backed notes in Rust

A note-taking client backed by **Cloud Firestore**, using Firebase Auth
for user identification. Notes are stored in a collection called
`notes` where each note document contains the user's content and
metadata. Users can only see their own notes (enforced by security
rules).

The Firebase project it points at by default is the one in
[IMPLEMENT.MD](IMPLEMENT.MD) (`russ-8bb71`, database `(default)`).

## Quick start

This crate can be used as a library or via its CLI (when compiled
with the `cli` feature):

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
use note_taker::{FirebaseConfig, FirestoreClient, Note};

let config = FirebaseConfig::default();
let mut client = FirestoreClient::new(config, None)?
    .with_id_token("id_token_from_auth")?
    .with_user_id("user_uid_from_auth");

let note = client.create_note("my-note-title", "Hello Firestore!")?;
println!("Created note '{}': {}", note.id, note.content);

// List notes newest-first
let notes = client.list_notes(20, Some(&note.user_id))?;
for n in &notes {
    println!("  {} - {}", n.created_at, n.content);
}
```

### GUI

A windowed egui GUI built on the `chat_firebase_gui`-style pattern
(`rust/chat_firebase/gui`) is provided under [`rust/chat_firebase/gui/README.MD`](gui/README.MD):
sign in with Firebase Auth, pick or enter a Firestore chat room,
read its messages, and send new ones — all driven by the same REST client.
It shows:
- **Status line** — who is signed in and which room is open, or
  `Not signed in — sign in below to chat.`
- **Auth panel** — email/password fields with Sign in / Sign up / Anonymous buttons.
- **Token expiration** — header with wall-clock expiry and countdown
  (orange inside the last 15 minutes, red once expired).
- **Username** — display name stamped on outgoing messages.
- **Rooms** panel — list of rooms, refresh, Enter/create.
- **Messages** panel — scrollable latest messages per room.
- **Composer** — type and press Send/Enter.
- **Events** — last actions (sign-in results, token refreshes, etc.).

All network work runs on background threads whose results the window polls
each frame, so the UI never freezes while waiting on Firestore/Auth.
Run it from the repo root:

```sh
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -p chat_firebase_gui   # egui window
# Or build the standalone note_taker binary:
cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -- show-config
```

`note_taker show-config` prints the resolved values. For more details see
`rust/chat_firebase/gui/README.MD`.

## Building and running

On Linux the GUI needs the windowing/GL development libraries eframe's winit/wgpu backend links against. These are the same packages `../../build-scripts/Dockerfile` installs for the repo's ggez apps:

```sh
sudo apt install libx11-dev libxext-dev libxrandr-dev \
  libxcursor-dev libxfixes-dev libxi-dev libxinerama-dev \
  libxkbcommon-dev libwayland-dev wayland-protocols \
  libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev libxkbcommon-x11-0
```

(Note: `-dev` packages alone are not enough; the missing system library
`libxkbcommon-x11-0` causes `Library libxkbcommon-x11.so could not be loaded`.
See "Building and running" in `rust/chat_firebase/gui/README.MD`.)

On Windows nothing extra is needed beyond the usual Rust MSVC toolchain.

```sh
# From the repository root:
cargo run --manifest-path Cargo.toml -p chat_firebase_gui             # egui window
cargo run --manifest-path Cargo.toml -p chat_firebase_gui -- --check   # print the resolved config once; exit 1 if invalid
cargo run --manifest-path Cargo.toml -p chat_firebase_gui -- --help     # usage
```

`framew` 0.38 requires a recent Rust (its crate `rust-version` is 1.95); `cargo` will tell you if the toolchain is too old.

Firebase configuration is resolved exactly like the CLI's: built-in defaults from `../IMPLEMENT.MD`, overridden by the `FIREBASE_*` environment variables (see `../README.MD` → "Configuration").
`--check` prints the resolved values (apiKey shown only as `…last4`).

## What the window shows

- **Status line** — who is signed in and which room is open, or
  `Not signed in — sign in below to chat.` while signed out.
- **Auth** — email/password fields with **Sign in** / **Sign up**
  buttons and a **Sign in anonymously** button. Email providers must
  be enabled in the Firebase console first (see `../README.MD` →
  "Setup"). While signed in, the panel instead shows the identity
  (`email`, Auth uid), a **Sign out** button (forgets the token locally),
  and a **⟳ Refresh token** button.
- **Token expiration (always on screen)** — the header shows
  `Token expires at HH:MM:SS UTC — 42m 17s remaining` for the whole
  session, ticking once a second. The text turns **orange** inside
  the last 15 minutes and **red** once expired
  (`Token expired at … — expired 3m 12s ago`). See "Token rotation"
  below.
- **Username** — the display name stamped on outgoing messages
  (the free-form `sender` field, same as the CLI; `senderId` still
  carries the Auth uid for security rules).
- **Rooms** (left panel) — the room list from `list_rooms()`, click to
  open one, **⟳ Refresh rooms** to reload, and an
  **Enter / create room** box: typing a name opens it (created by
  the first message sent to it, exactly like the CLI's `send`).
- **Messages** (centre) — the selected room's latest 200 messages,
  oldest first, in a bottom-sticking scroll area. The room reloads
  in the background every 5 seconds while signed in, so other clients'
  messages appear on their own; it also reloads right after you send.
- **Composer** (bottom) — type and press **Send** or Enter.
- **Events** — the last few actions (sign-in results, token
  refreshes with the new expiry, room loads, send failures).

All network calls run on background threads whose results the window polls
each frame, so the UI never freezes while waiting on the network.

## Token rotation

Firebase ID tokens live about an hour. When the remaining lifetime drops to 15 minutes or less, the GUI exchanges the stored refresh token for a fresh ID token in the background (`FirestoreClient::refresh_session`) and adopts the new session/expiry — no re-sign-in, no restart. A manual **Refresh token** button rotates immediately regardless of the remaining lifetime. Tokens are kept in memory only; closing the window discards them (sign in again next launch), matching the CLI's no-persistence design.

The **⟳ Refresh token** button rotates immediately on demand, regardless of the remaining lifetime (still one at a time). Tokens are kept in memory only: closing the window discards them (sign in again next launch), matching the CLI's no-persistence design.

## Modes

- **Default** — the egui window above.
- **`--check`** — prints the resolved Firebase config once; exit 1 if invalid. Needs no display and makes no network calls; useful as a build smoke test.
- **`--help`** — prints usage.

## Testing

```sh
cargo test --manifest-path rust/chat_firebase/Cargo.toml -p chat_firebase_gui
cargo test --manifest-path rust/chat_firebase/Cargo.toml --workspace
```
The GUI tests need no display and no network: they cover the token expiry math, the 15-minute rotation threshold boundary, the expiration/countdown text, session adoption, signed-out/signed-in predicates, sign-out, blank draft handling, event-log capping, and the headless `--check` contract. The egui drawing code (`App::ui`/`show`) and the live sign-in/refresh/chat calls are exercised by building/running the binary on a desktop — egui state that needs a frame is not constructible in a plain unit test, and there is no local fake Firestore/Auth server to test the refresh round-trip against offline.

Troubleshooting display problems is covered in `../README.MD`. GUI-specific notes:
- Window fails to open / `could not run the Firebase Chat GUI` — no display (`$DISPLAY`/`$WAYLAND_DISPLAY` unset, e.g. SSH without forwarding or a container): use `--check`, the CLI (`cargo run -p chat_firebase`), or run under `xvfb-run`.
- `Library libxkbcommon-x11.so could not be loaded` — install `libxkbcommon-x11-0` (see "Building and running"); this is a missing system library in the *environment*, identical for every eframe GUI in this repo.
- Build fails inside `wgpu`/`winit`/X11 crates — a `-dev` package from the list above is missing; the repo's `../../build-scripts/Dockerfile` image installs all of them.
- `WGPU error: Failed to create surface...` — the container/VM has no usable GPU/windowing surface (common under plain `xvfb-run`): the window cannot open there regardless of code. Use `--check` (which needs no display) or run on a real desktop.

## Token rotation
... (same as existing)

## Modes
... (same as existing)

## Screenshot capture
... (same as existing)

## Docker Build
... (same as existing)

## Key Files
... (same as existing)

## OpenCode tasks
source scripts/opencode-common.sh

## Windows setup
... (same as existing)

## Docker Build
... (same as existing)

## Quoting
... (same as existing)

## Code coverage
... (same as existing)

## Checkers
... (same as existing)

## Code style
... (same as existing)

## CI gate
... (same as existing)

## GitHub workflow
... (same as existing)

## References
... (same as existing)

## Limitations / not implemented
... (same as existing)

## Security status of the configured project (read first)
... (same as existing)

## ⚠️ Security status of the configured project (read first)
... (same as existing)

## How it works
... (same as existing)

## Signal flow (non-trickle, polled)
... (same as existing)

## Data model
... (same as existing)

## Firestore REST calls used
... (same as existing)

## Authentication
... (same as existing)

## Setup (Firebase console, once)
... (same as existing)

## Library use
... (same as existing)

## Commands reference
... (same as existing)

## Global flags
... (same as existing)

## Common failures
... (same as existing)

## Limitations / not implemented
... (same as existing)

## References
... (same as existing)