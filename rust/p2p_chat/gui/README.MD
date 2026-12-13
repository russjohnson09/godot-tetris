# p2p_chat_gui

A windowed **egui GUI** for the [`p2p_chat`](../README.MD) library,
built with [eframe](https://crates.io/crates/eframe) (egui's native
windowing framework: winit event loop + wgpu renderer, Wayland/X11 on
Linux). Listen on a TCP port, discover LAN peers via mDNS, or dial an
address a peer shared with you — then chat over the one direct TCP
connection, with **no server of any kind**. This is the windowed
counterpart of the CLI demo binary in `../src/main.rs` (`listen` /
`dial` / `discover` subcommands).

This is its own Cargo project (`gui/Cargo.toml`, package/binary
`p2p_chat_gui`) and a member of the shared workspace rooted at
`../Cargo.toml` together with the `p2p_chat` library — the same
layout as `rust/tts_wrapper`, `rust/microphone` and `rust/loss`. It
depends on the library (by path), on `eframe` (which re-exports egui
as `eframe::egui`, so the GUI code uses `eframe::egui` with no
separate egui dependency), and on `mdns-sd` only for the
`ServiceDaemon` keep-alive type that `p2p_chat::advertise` returns.
The CLI demo under `../src/` is **not modified** by this GUI: both
front ends are independent clients of the same library. The GUI needs
a display; the CLI does not.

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
`-dev` packages alone are not enough to open a window.) The library
itself needs nothing beyond std TCP + mDNS multicast.

On Windows nothing extra is needed beyond the usual Rust MSVC
toolchain (winit/wgpu use the platform windowing/GPU APIs).

```sh
# From the repository root:
cargo run --manifest-path rust/p2p_chat/Cargo.toml -p p2p_chat_gui             # egui window
cargo run --manifest-path rust/p2p_chat/Cargo.toml -p p2p_chat_gui -- --check  # brief mDNS browse once; exit 1 if browsing fails
cargo run --manifest-path rust/p2p_chat/Cargo.toml -p p2p_chat_gui -- --help

# Or from rust/p2p_chat/gui/:
cargo run --manifest-path Cargo.toml
cargo run --manifest-path Cargo.toml -- --check
```

`eframe` 0.38 requires a recent Rust (its crate `rust-version` is
1.95); `cargo` will tell you if the toolchain is too old.

## What the window shows

- **Status line** — `Not connected`, `Listening on …` (with the LAN
  address to share when one is known), `Connecting to …`, the
  `Searching … via mDNS` state, or `Connected to <peer>`.
- **1. Listen** — optional display name, bind IP (default `0.0.0.0`;
  use `::` for IPv6), and port (blank = the OS picks an ephemeral
  one; the status line then shows the real port to share). With
  **Announce on LAN (mDNS)** on (default) the listener announces
  itself so same-Wi-Fi peers can discover it. **Stop listening**
  wakes the blocked accept with a throwaway loopback connection and
  withdraws the announcement.
- **2. Discover** — browses `_p2pchat._tcp.local.` for 3 seconds and
  lists the peers that announced themselves; each row's **Dial**
  button connects straight to that peer.
- **3. Dial** — type a peer address shared out-of-band
  (`192.168.1.20:4700`, `my-pc.local:4700`, `[2001:db8::1]:4700`)
  and press **Connect**. Across the internet this needs the
  listening side to be reachable at that address (public IPv4 with a
  router port-forward, or global IPv6) — see `../README.MD` for why
  no-server means no CGNAT traversal.
- **Conversation** — the transcript (`You: …` / `Peer: …` /
  `System: …`), a one-line input (Enter or **Send** sends; a draft
  of exactly `/quit` also leaves, like the CLI), and **Disconnect**
  (sends `/quit`, then closes). The last few events are listed
  under **Events**; **Help** explains the model and the plaintext
  (no authentication/encryption) warning.

All blocking work — bind/accept, connect, the 3-second mDNS browse,
and line receiving — runs on background threads whose results the
window polls each frame, so the UI never freezes while waiting.

## Modes

- **Default** — the egui window above.
- **`--check`** — prints the mDNS service type and this machine's
  primary LAN IPv4, runs one brief (500 ms) discovery browse, and
  prints any peers found. Exits `0` when the browse completes
  (including "no peers"), `1` when browsing itself fails (e.g. no
  multicast-capable interface). Needs no display; useful as a smoke
  test.
- **`--help`** — prints usage.

## Testing

```sh
cargo test --manifest-path rust/p2p_chat/Cargo.toml -p p2p_chat_gui
cargo test --manifest-path rust/p2p_chat/Cargo.toml --workspace
```

The GUI tests need no display: they cover bind/port formatting and
parsing, the idle/action-availability states, status text per
phase, discovery-result handling, log/transcript capping, loopback
send/receive through the real `p2p_chat` transport (including
`/quit` in both directions), and the headless `--check` contract.
The egui drawing code (`App::ui`/`show`) itself is exercised by
building/running the binary on a desktop (or under `xvfb-run`) —
egui state that needs a frame is not constructible in a plain unit
test.

Troubleshooting network/discovery problems is covered in
`../README.MD`. GUI-specific notes:

- **Window fails to open / `could not run the P2P Chat GUI`** — no
  display (`$DISPLAY`/`$WAYLAND_DISPLAY` unset, e.g. SSH without
  forwarding or a container): use `--check`, the CLI demo
  (`cargo run -p p2p_chat`), or run under `xvfb-run`.
- **Build fails inside `wgpu`/`winit`/X11 crates** — a `-dev`
  package from the list above is missing; the repo's
  `../../build-scripts/Dockerfile` image installs all of them.
- **`WGPU error: Failed to create surface...`** — the container/VM
  has no usable GPU/windowing surface (common under plain
  `xvfb-run`): the window cannot open there regardless of chat.
  Use `--check` (which needs no display) or run on a real desktop.
- **Discover finds nobody** — the other peer must press **Listen**
  (with **Announce on LAN** on) in a `p2p_chat` window/CLI on the
  same Wi-Fi; guest/client isolation on some routers blocks mDNS.
  Dialing the shown address directly still works.
