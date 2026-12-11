# microphone_ui

A simple **terminal UI** for the [`microphone`](../README.MD) library. It
lists the system's microphone/input devices, shows which one is the
default, and — while listening — a live peak/RMS level meter with a
speech-vs-quiet indicator, all driven by the library's device
enumeration (`list_input_devices`, `default_input_device`), capture
(`MicrophoneCapture`) and level detection (`LevelDetector`) APIs.

This is its own Cargo project (`ui/Cargo.toml`, package/binary
`microphone_ui`) and a member of the shared workspace rooted at
`../Cargo.toml` together with the `microphone` library — the same
layout as `rust/tetris` and `rust/openrouter_chat`. It depends only on
the library (by path) and `std`: no new crates.

## Why a terminal UI?

A windowed UI (e.g. `ggez`, as used by the tetris and openrouter_chat
apps in this repo) needs display/GL development libraries to build
(`build-scripts/Dockerfile` installs them for that reason). The
terminal UI builds and runs anywhere the library itself does —
including headless Ubuntu machines and CI runners with no display —
using the exact same dependencies (`cpal`/ALSA on Ubuntu, WASAPI on
Windows). The screen state and rendering (`MicUi`, `render_meter` in
`src/main.rs`) are kept separate from terminal input/output, so a
windowed front end can reuse them later.

## Building and running

On Ubuntu, the same build dependency as the library applies
(`sudo apt install libasound2-dev`); see `../README.MD`.

```sh
# From the repository root:
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_ui                # interactive UI
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_ui -- --check     # list devices once; exit 1 if none
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_ui -- --help

# Or from rust/microphone/ui/:
cargo run --manifest-path Cargo.toml
cargo run --manifest-path Cargo.toml -- --check
```

On a desktop with a microphone the UI starts listening immediately;
without one (containers, CI, no sound hardware) it still opens and
shows the "no microphone available" state — press `r` after connecting
a microphone or starting a sound server.

Example screen (no microphone present):

```
Microphone UI
=============
Devices (0):
  (none found)
  Check a microphone is connected/enabled and a sound
  server is running (e.g. `pactl list sources`).
Default microphone: none
Status: no microphone available — press [r] after connecting one
Threshold (RMS): 0.010   ['+' raise / '-' lower]

Peak  [░░░░░░░░░░░░░░░░░░░░░░░░] 0.000
RMS   [░░░░░░░░░░░░░░░░░░░░░░░░] 0.000
Speech: --
Chunks received: 0 (0 samples)
Events:
  - 0 input device(s) found
Keys: [l] listen/stop  [r] refresh devices  [+/-] threshold  [h] help  [q] quit
```

With a microphone and sound coming in, the meter fills up and the
`Speech:` line flips between `SPEECH` and `quiet` (with a short
hangover bridging pauses between words, via `LevelDetector`).

## Keys

| Key | Action |
| --- | --- |
| `l` | Start/stop listening on the default microphone |
| `r` | Refresh the input-device list |
| `+` / `-` | Raise/lower the RMS speech threshold (clamped to `0.0..=1.0`, starts at the library default `0.01`) |
| `h` | Toggle extended help |
| `q` | Quit (restores the terminal) |

On a real terminal the UI puts stdin into cbreak mode (`stty -echo
-icanon`) so keys act immediately without Enter, and restores it on
exit. If stdin is not a terminal (piped input), keys still work in
cooked mode (they take effect after Enter) and EOF quits the UI. If
you interrupt it with Ctrl-C and echo stays off, run `stty sane` once
in that terminal.

## Modes

- **Interactive (default)** — the live screen above. Refreshes about
  every 50 ms from whatever chunks the capture stream has delivered.
- **`--check`** — prints the enumerated devices and the default
  microphone once, then exits `0` if a microphone is present and `1`
  otherwise (the same convention as the library demo binary's `list`
  command). Useful as a smoke test.
- **`--help`** — prints usage.

## Features of the library backend

The UI uses the `microphone` crate with its default features, which
include cpal's `pulseaudio` host: on an Ubuntu desktop with a running
PulseAudio server (or PipeWire's `pipewire-pulse`), devices are
enumerated from the sound server — the same list `pactl list sources`
shows, including virtual sources like the sibling crate's
`a4_virtual_mic` — with cpal's ALSA host as the fallback when no server
answers (so headless/CI machines behave as before). The native PipeWire
host remains opt-in: enable the `pipewire` feature on the dependency in
`ui/Cargo.toml` (`microphone = { path = "..", features = ["pipewire"] }`,
with `libpipewire-0.3-dev` installed; see `../README.MD`).

## Testing

```sh
cargo test --manifest-path rust/microphone/Cargo.toml -p microphone_ui
cargo test --manifest-path rust/microphone/Cargo.toml --workspace
```

The UI tests need no audio hardware: they cover the key mapping, the
meter rendering and threshold clamping (pure functions), chunk
processing into the level detector/counters with synthetic samples,
the no-microphone screen, and device-enumeration smoke tests. The
library's own tests are unchanged.

Troubleshooting capture/device problems (no devices listed, ALSA
errors, silence, busy device) is covered in `../README.MD`.
