# microphone_gui

A windowed **egui GUI** for the [`microphone`](../README.MD) library,
built with [eframe](https://crates.io/crates/eframe) (egui's native
windowing framework: winit event loop + wgpu renderer, Wayland/X11 on
Linux). It lists the system's microphone/input devices, shows which one
is the default, and — while listening — a live peak/RMS meter, a
level-history graph and a speech-vs-quiet indicator, all driven by the
library's device enumeration (`list_input_devices`,
`default_input_device`), capture (`MicrophoneCapture`) and level
detection (`LevelDetector`) APIs. Optionally it can also **play the
microphone input back through the default speakers** (the library's
`SpeakerPlayback`, resampled to the output device's rate) from a
checkbox + volume slider — live monitoring.

This is its own Cargo project (`gui/Cargo.toml`, package/binary
`microphone_gui`) and a member of the shared workspace rooted at
`../Cargo.toml` together with the `microphone` library and the
`microphone_ui` terminal crate — the same layout as `rust/tetris` and
`rust/openrouter_chat`. It depends on the library (by path) and on
`eframe` (which re-exports egui as `eframe::egui`, so the GUI code uses
`eframe::egui` with no separate egui dependency).

The terminal UI under [`../ui/`](../ui/README.MD) is a separate crate
and is **not modified** by this GUI: both front ends are independent
clients of the same library, and the terminal UI still builds and runs
exactly as before (`cargo run -p microphone_ui`). The GUI needs a
display; the terminal UI does not.

## Building and running

On Ubuntu the GUI needs everything the library needs
(`sudo apt install libasound2-dev`, see `../README.MD`) plus the
windowing/GL development libraries eframe's winit/wgpu backend links
against. These are the same packages `../../build-scripts/Dockerfile`
installs for the repo's ggez apps:

```sh
sudo apt install libasound2-dev libx11-dev libxext-dev libxrandr-dev \
  libxcursor-dev libxfixes-dev libxi-dev libxinerama-dev \
  libxkbcommon-dev libwayland-dev wayland-protocols \
  libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev libxkbcommon-x11-0
```

(`libxkbcommon-x11-0` is the runtime library winit loads on X11; the
`-dev` packages alone are not enough to open a window.)

On Windows nothing extra is needed beyond the usual Rust MSVC toolchain
(WASAPI for audio comes from the `microphone` library's cpal backend,
and winit/wgpu use the platform windowing/GPU APIs).

```sh
# From the repository root:
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_gui                # egui window
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_gui -- --check     # list devices once; exit 1 if none
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_gui -- --help

# Or from rust/microphone/gui/:
cargo run --manifest-path Cargo.toml
cargo run --manifest-path Cargo.toml -- --check
```

`eframe` 0.38 requires a recent Rust (its crate `rust-version` is
1.95); `cargo` will tell you if the toolchain is too old.

On a desktop with a microphone the GUI starts listening immediately;
without one (containers, CI, no sound hardware) it still opens and
shows the "no microphone available" state — press **Refresh devices**
after connecting a microphone or starting a sound server.

## What the window shows

- **Start/Stop listening** — toggles capture from the default
  microphone (`MicrophoneCapture`); auto-started on launch when a
  microphone is present, like the terminal UI.
- **Status line** — the capturing device with its sample rate,
  channel count and sample format, or why nothing is being captured;
  when speaker playback is on it also names the playback device, and
  ticking the playback checkbox before listening says to start
  listening to hear the microphone.
- **Play microphone input back through the default speakers** —
  checkbox that plays whatever the selected microphone hears straight
  back out of the default speakers, plus a **Playback volume** slider
  (`0.0..=1.0`, default `1.0`; dragging applies live, the change is
  logged when the drag ends). Playback follows listening: it opens
  when capture starts (at the capture's sample rate), stops when
  capture stops, and restarts at the new rate when you switch devices
  with **Listen**; the checkbox state itself persists across those.
  A warning under the checkbox recommends headphones — mic audio
  through nearby speakers feeds back and howls.
- **Speech threshold (RMS)** — a slider (dragging updates the
  `LevelDetector` live; the change is logged when the drag ends) plus
  `-`/`+` buttons stepping by `0.005`. Clamped to `0.0..=1.0`, starts
  at the library default `0.01`.
- **Peak / RMS bars** — live level of the latest captured chunk
  (`1.000` is full scale), with numeric readouts.
- **Speech indicator** — `SPEECH` (green) / `quiet` / `--` before the
  first chunk. A short hangover bridges pauses between words, via
  `LevelDetector::with_hangover`.
- **Level-history graph** — the last 120 chunks' peak (blue) and RMS
  (amber) levels, with a red line at the current threshold.
- **Devices (n)** — every input device with its id and a `(default)`
  marker, plus the default microphone's name; **Refresh devices**
  re-enumerates. The list is scrollable vertically when there are many
  devices.
- **Events** — the last few actions (devices found, listening started/
  stopped, threshold changes, stream end).
- **Help** — a collapsible explanation of the meter and controls.

While listening the window repaints about every 50 ms and drains
whatever audio chunks have arrived (non-blocking), matching the
terminal UI's cadence. Capture problems (no device, device unplugged)
are reported in the status line/event log instead of closing the
window.

## Modes

- **Default** — the egui window above.
- **`--check`** — prints the enumerated devices and the default
  microphone once (plus the default speaker playback would use),
  then exits `0` if a microphone is present and `1`
  otherwise (the same convention as the terminal UI and the library
  demo binary's `list` command). Needs no display; useful as a smoke
  test.
- **`--help`** — prints usage.

## Features of the library backend

The GUI uses the `microphone` crate with its default features, which
include cpal's `pulseaudio` host: on an Ubuntu desktop with a running
PulseAudio server (or PipeWire's `pipewire-pulse`), devices are
enumerated from the sound server — the same list `pactl list sources`
shows, including virtual sources like the sibling crate's
`a4_virtual_mic` — with cpal's ALSA host as the fallback when no server
answers (so headless/CI machines behave as before). The native PipeWire
host remains opt-in: enable the `pipewire` feature on the dependency in
`Cargo.toml` (`microphone = { path = "..", features = ["pipewire"] }`,
with `libpipewire-0.3-dev` installed; see `../README.MD`).

## Testing

```sh
cargo test --manifest-path rust/microphone/Cargo.toml -p microphone_gui
cargo test --manifest-path rust/microphone/Cargo.toml --workspace
```

The GUI tests need no display and no audio hardware: they cover the
threshold/level clamping, default-device resolution, history-graph
point mapping and capping, chunk processing into the level
detector/counters/history with synthetic samples, the no-microphone
states, device-enumeration smoke tests, and the speaker-playback state
machine (desired on/off state vs. live stream, volume clamping,
playback stopping with capture, clean failure without a device). The
egui drawing code
(`App::ui`/`show`) itself is exercised by building/running the binary
on a desktop (or under `xvfb-run`) — egui state that needs a frame is
not constructible in a plain unit test.

Troubleshooting capture/device problems (no devices listed, ALSA
errors, silence, busy device) is covered in `../README.MD`. GUI-specific
notes:

- **Window fails to open / `could not run the microphone GUI`** — no
  display (`$DISPLAY`/`$WAYLAND_DISPLAY` unset, e.g. SSH without
  forwarding or a container): use `--check`, the terminal UI
  (`cargo run -p microphone_ui`), or run under `xvfb-run`.
- **Build fails inside `wgpu`/`winit`/X11 crates** — a `-dev` package
  from the list above is missing; the repo's
  `../../build-scripts/Dockerfile` image installs all of them.
- **`WGPU error: Failed to create surface...`** — the container/VM has
  no usable GPU/windowing surface (common under plain `xvfb-run`):
  the window cannot open there regardless of audio. Use `--check`
  (which needs no display) or run on a real desktop.
- **Loud howl with playback on** — the microphone is hearing the
  speakers. Use headphones, lower the Playback volume, or move the
  microphone away from the speakers.
