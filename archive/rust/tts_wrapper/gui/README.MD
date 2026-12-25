# tts_wrapper_gui

A windowed **egui GUI** for the [`tts_wrapper`](../README.MD) library,
built with [eframe](https://crates.io/crates/eframe) (egui's native
windowing framework: winit event loop + wgpu renderer, Wayland/X11 on
Linux). Pick one of the operating system's own text-to-speech voices,
type text into a box, and press **Speak** to hear it spoken aloud —
all driven by the library's `TtsSpeaker` API (`voice_names`,
`current_voice_name`, `set_voice_by_name`, `say_now`, `stop`). This is
the windowed counterpart of the demo binary in `../src/main.rs`
(`tts_wrapper`, which speaks from the command line / `--voices`).

This is its own Cargo project (`gui/Cargo.toml`, package/binary
`tts_wrapper_gui`) and a member of the shared workspace rooted at
`../Cargo.toml` together with the `tts_wrapper` library — the same
layout as `rust/microphone` and `rust/loss`. It depends on the library
(by path) and on `eframe` (which re-exports egui as `eframe::egui`, so
the GUI code uses `eframe::egui` with no separate egui dependency).
The demo binary under `../src/` is **not modified** by this GUI: both
front ends are independent clients of the same library. The GUI needs
a display; the demo does not.

## Building and running

On Linux the GUI needs everything the library needs (the Speech
Dispatcher client headers, `sudo apt install libspeechd-dev`, see
`../README.MD`) plus the windowing/GL development libraries eframe's
winit/wgpu backend links against. These are the same packages
`../../build-scripts/Dockerfile` installs for the repo's ggez apps:

```sh
sudo apt install libspeechd-dev libx11-dev libxext-dev libxrandr-dev \
  libxcursor-dev libxfixes-dev libxi-dev libxinerama-dev \
  libxkbcommon-dev libwayland-dev wayland-protocols \
  libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev libxkbcommon-x11-0
```

(`libxkbcommon-x11-0` is the runtime library winit loads on X11; the
`-dev` packages alone are not enough to open a window.)

On Windows nothing extra is needed beyond the usual Rust MSVC
toolchain (SAPI/WinRT speech comes from the `tts` crate, and
winit/wgpu use the platform windowing/GPU APIs).

```sh
# From the repository root:
cargo run --manifest-path rust/tts_wrapper/Cargo.toml -p tts_wrapper_gui             # egui window
cargo run --manifest-path rust/tts_wrapper/Cargo.toml -p tts_wrapper_gui -- --check  # list voices once; exit 1 if no speech service
cargo run --manifest-path rust/tts_wrapper/Cargo.toml -p tts_wrapper_gui -- --help

# Or from rust/tts_wrapper/gui/:
cargo run --manifest-path Cargo.toml
cargo run --manifest-path Cargo.toml -- --check
```

`eframe` 0.38 requires a recent Rust (its crate `rust-version` is
1.95); `cargo` will tell you if the toolchain is too old.

On a desktop with a speech service the GUI lists its voices and is
ready to speak. On a machine without one (containers, CI, no
`speech-dispatcher` daemon on Linux) it still opens and shows the
"No speech service available" state — install/enable your OS speech
service, then press **Refresh voices**.

## What the window shows

- **Status line** — `Speaking with '<voice>'…` while an utterance
  plays, `Ready — '<voice>' selected (N voices available)` otherwise,
  or why no speech service answered (including the underlying error).
- **Voice** — a combo box over the OS voices enumerated by
  `voice_names()`; picking one applies it immediately via
  `set_voice_by_name()`. The engine's current voice is selected on
  open. **Refresh voices** re-enumerates (keeping the selection when
  it is still listed, else falling back to the current/first voice).
- **Text box** — a multi-line field pre-filled with a demo sentence.
  **Speak** (or Ctrl+Enter) speaks its contents now (`say_now`), so
  pressing Speak again re-speaks the current text with the current
  voice, interrupting whatever was playing. Speak is disabled without
  a speaker or with empty/whitespace-only text. **Stop** halts speech
  and clears the queue; **Clear** empties the text box.
- **Events** — the last few actions (voices enumerated, voice changed,
  spoken text preview, stop, and any failures).
- **Help** — a collapsible explanation of the controls.

While speaking the window repaints about every 150 ms so the status
flips back to "Ready" promptly when the utterance ends. Speech
problems (no service, voice listing/selection failures) are reported
in the status line/event log instead of closing the window.

## Modes

- **Default** — the egui window above.
- **`--check`** — connects to the OS speech service and prints its
  voices plus the current voice once (the GUI counterpart of the demo
  binary's `--voices`), then exits `0`; exits `1` with a tip when no
  speech service is available. Needs no display; useful as a smoke
  test.
- **`--help`** — prints usage.

## Testing

```sh
cargo test --manifest-path rust/tts_wrapper/Cargo.toml -p tts_wrapper_gui
cargo test --manifest-path rust/tts_wrapper/Cargo.toml --workspace
```

The GUI tests need no display and no speech service: they cover the
event-log capping and text previews, the no-speech-service states
(status text, disabled Speak, speak/stop logging instead of
panicking), voice-selection recording, the no-op refresh without a
speaker, and the headless `--check` contract. The egui drawing code
(`App::ui`/`show`) itself is exercised by building/running the binary
on a desktop (or under `xvfb-run`) — egui state that needs a frame is
not constructible in a plain unit test.

Troubleshooting speech-service/display problems is covered in
`../README.MD`. GUI-specific notes:

- **Window fails to open / `could not run the TTS GUI`** — no display
  (`$DISPLAY`/`$WAYLAND_DISPLAY` unset, e.g. SSH without forwarding or
  a container): use `--check`, the demo binary
  (`cargo run -p tts_wrapper`), or run under `xvfb-run`.
- **Build fails inside `wgpu`/`winit`/X11 crates** — a `-dev` package
  from the list above is missing; the repo's
  `../../build-scripts/Dockerfile` image installs all of them.
- **`WGPU error: Failed to create surface...`** — the container/VM has
  no usable GPU/windowing surface (common under plain `xvfb-run`):
  the window cannot open there regardless of speech. Use `--check`
  (which needs no display) or run on a real desktop.
- **No voices listed / `No speech service available`** — the OS speech
  service is not running (on Linux: start the `speech-dispatcher`
  daemon, e.g. `speech-dispatcher -s` or via your desktop's settings);
  the demo binary's `--voices` shows the same state from the terminal.
