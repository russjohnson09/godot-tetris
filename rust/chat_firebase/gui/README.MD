# chat_firebase_gui

A windowed **egui GUI** for the [`chat_firebase`](../README.MD) library,
built with [eframe](https://crates.io/crates/eframe) (egui's native
windowing framework: winit event loop + wgpu renderer, Wayland/X11 on
Linux). Sign in with Firebase Auth, pick or enter a Firestore chat
room, read its (scrollable) messages, and send new ones — all driven
by the library's `FirestoreClient` API (`sign_in_with_email`,
`sign_up_with_email`, `sign_in_anonymously`, `refresh_session`,
`list_rooms`, `list_messages`, `send_message`). This is the windowed
counterpart of the CLI in `../src/main.rs` (`chat_firebase`,
`send`/`list`/`list-rooms`/…).

This is its own Cargo project (`gui/Cargo.toml`, package/binary
`chat_firebase_gui`) and a member of the shared workspace rooted at
`../Cargo.toml` together with the `chat_firebase` library — the same
layout as `rust/p2p_chat`, `rust/tts_wrapper`, `rust/microphone` and
`rust/loss`. It depends on the library (by path) and on `eframe`
(which re-exports egui as `eframe::egui`, so the GUI code uses
`eframe::egui` with no separate egui dependency) plus `chrono` for
the expiration clock formatting. The CLI binary under `../src/` is
**not modified** by this GUI: both front ends are independent clients
of the same library. The GUI needs a display; the CLI does not.

## Building and running

On Linux the GUI needs the windowing/GL development libraries
eframe's winit/wgpu backend links against. These are the same
packages `../../build-scripts/Dockerfile` installs for the repo's
ggez apps:

```sh
sudo apt install libx11-dev libxext-dev libxrandr-dev \
  libxcursor-dev libxfixes-dev libxi-dev libxinerama-dev \
  libxkbcommon-dev libwayland-dev wayland-protocols \
  libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev libxkbcommon-x11-0
```

(`libxkbcommon-x11-0` is the runtime library winit loads on X11; the
`-dev` packages alone are not enough to open a window — without it
the process panics with `Library libxkbcommon-x11.so could not be
loaded` the moment the window is created.)

On Windows nothing extra is needed beyond the usual Rust MSVC
toolchain (the REST calls use pure-Rust rustls TLS from the library,
and winit/wgpu use the platform windowing/GPU APIs).

```sh
# From the repository root:
cargo run --manifest-path rust/chat_firebase/Cargo.toml -p chat_firebase_gui             # egui window
cargo run --manifest-path rust/chat_firebase/Cargo.toml -p chat_firebase_gui -- --check  # print resolved config once; exit 1 if invalid
cargo run --manifest-path rust/chat_firebase/Cargo.toml -p chat_firebase_gui -- --help

# Or from rust/chat_firebase/gui/:
cargo run --manifest-path Cargo.toml
cargo run --manifest-path Cargo.toml -- --check
```

`eframe` 0.38 requires a recent Rust (its crate `rust-version` is
1.95); `cargo` will tell you if the toolchain is too old.

Firebase configuration is resolved exactly like the CLI's: built-in
defaults from `../IMPLEMENT.MD`, overridden by the `FIREBASE_*`
environment variables (see `../README.MD` → "Configuration").
`--check` prints the resolved values (apiKey shown only as `…last4`).

## What the window shows

- **Status line** — who is signed in and which room is open, or
  `Not signed in — sign in below to chat.` while signed out.
- **Auth** — email/password fields with **Sign in** / **Sign up**
  buttons and a **Sign in anonymously** button. Email providers must
  be enabled in the Firebase console first (see `../README.MD` →
  "Setup"). While signed in, the panel instead shows the identity
  (`email`, Auth uid), a **Sign out** button (forgets the token
  locally), and a **⟳ Refresh token** button.
- **Token expiration (always on screen)** — the header shows
  `Token expires at HH:MM:SS UTC — 42m 17s remaining` for the whole
  session, ticking once a second. The text turns **orange** inside
  the last 15 minutes and **red** once expired
  (`Token expired at … — expired 3m 12s ago`). See "Token rotation"
  below.
- **Username** — the display name stamped on outgoing messages
  (the free-form `sender` field, same as the CLI; `senderId` still
  carries the Auth uid for security rules).
- **Rooms** (left panel) — the room list from `list_rooms()`,
  click to open one, **⟳ Refresh rooms** to reload, and an
  **Enter / create room** box: typing a name opens it (created by
  the first message sent to it, exactly like the CLI's `send`).
- **Messages** (centre) — the selected room's latest 200 messages,
  oldest first, in a bottom-sticking scroll area. The room reloads
  in the background every 5 seconds while signed in, so other
  clients' messages appear on their own; it also reloads right
  after you send.
- **Composer** (bottom) — type and press **Send** or Enter.
- **Events** — the last few actions (sign-in results, token
  refreshes with the new expiry, room loads, send failures).
- **Help** — a collapsible explanation of the controls.

All network work runs on background threads whose results the
window polls each frame, so the UI never freezes while waiting on
Firestore/Auth (the library client is blocking reqwest).

## Token rotation

Firebase ID tokens expire after about an hour (`expiresIn` ≈ 3600 s).
The GUI records the wall-clock expiry (`obtained_at + expires_in_secs`)
when a session is adopted and then, every frame:

- if the remaining lifetime is **≤ 15 minutes** (900 s) and a refresh
  token is stored, it exchanges the refresh token for a fresh ID
  token via `FirestoreClient::refresh_session` in the background and
  adopts the new session/expiry — the chat continues uninterrupted;
- the attempt is throttled to at most one per 30 s so a failing
  refresh endpoint isn't hammered (a failed rotation is logged in
  Events and retried after the delay, until the token actually
  expires — at which point the red token line plus a fresh sign-in
  is the way back);
- if the session has no refresh token (not the case for the sign-in
  flows above, but possible in principle), no rotation is attempted
  and the countdown simply runs out — sign in again.

The **⟳ Refresh token** button rotates immediately on demand,
regardless of the remaining lifetime. Tokens are kept in memory
only: closing the window discards them (sign in again next launch),
matching the CLI's no-persistence design.

## Modes

- **Default** — the egui window above.
- **`--check`** — prints the resolved Firebase config the GUI would
  use (the GUI counterpart of the CLI's `show-config`) and exits
  `0`; exits `1` only if the config fails validation. Needs no
  display and makes no network calls; useful as a build smoke test.
- **`--help`** — prints usage.

## Testing

```sh
cargo test --manifest-path rust/chat_firebase/Cargo.toml -p chat_firebase_gui
cargo test --manifest-path rust/chat_firebase/Cargo.toml --workspace
```

The GUI tests need no display and no network: they cover the token
expiry math (`compute_expiry`, `remaining_secs`), the 15-minute
rotation threshold (`needs_refresh`, including the 900 s/901 s
boundary), the expiration/countdown text (`format_remaining`,
`token_line`), session adoption, the signed-out/signed-in
predicates (`can_send`, `status_text`), sign-out, the no-early-
rotation guard, event-log capping, and the headless `--check`
contract. The egui drawing code (`App::ui`/`show`) and the live
sign-in/refresh/chat calls are exercised by building/running the
binary on a desktop — egui state that needs a frame is not
constructible in a plain unit test, and there is no local fake
Firestore/Auth server to test the refresh round-trip against
offline.

Troubleshooting display problems is covered in `../README.MD`.
GUI-specific notes:

- **Window fails to open / `could not run the Firebase Chat GUI`** —
  no display (`$DISPLAY`/`$WAYLAND_DISPLAY` unset, e.g. SSH without
  forwarding or a container): use `--check`, the CLI
  (`cargo run -p chat_firebase`), or run under `xvfb-run`.
- **`Library libxkbcommon-x11.so could not be loaded`** — install
  `libxkbcommon-x11-0` (see "Building and running"); this is a
  missing system library in the *environment*, identical for every
  eframe GUI in this repo.
- **Build fails inside `wgpu`/`winit`/X11 crates** — a `-dev`
  package from the list above is missing; the repo's
  `../../build-scripts/Dockerfile` image installs all of them.
- **`WGPU error: Failed to create surface...`** — the container/VM
  has no usable GPU/windowing surface (common under plain
  `xvfb-run`): the window cannot open there regardless of code.
  Use `--check` (which needs no display) or run on a real desktop.
- **Sign-in fails with `OPERATION_NOT_ALLOWED`** — that provider
  (email/password or anonymous) isn't enabled in the Firebase
  console; see `../README.MD` → "Setup". `PERMISSION_DENIED` on
  chat operations means the deployed Firestore rules deny the
  token — same remedy.
