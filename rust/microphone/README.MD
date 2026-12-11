# microphone

A small, sharable Rust library that **detects microphone inputs**: it
enumerates the system's audio input devices, captures mono `f32` audio
from the default microphone, and measures level / voice activity
(peak, RMS, speech-vs-silence) so callers can tell whether a microphone
is present and whether it is picking up sound. It can also **play
captured audio back through the default speakers** (`SpeakerPlayback`):
push mono chunks in, and they are resampled to the output device's
rate, duplicated to its channels, converted to its sample format and
played at a settable volume (output devices are enumerated with
`list_output_devices` / `default_output_device` / `has_output_device`,
mirroring the input side).

The crate is built as both a shared library (`cdylib` — `.so`/`.dll`/`.dylib`)
and a normal Rust library (`rlib`), so other projects can either depend on it
as a crate or load the shared object, the same way `rust/soundboard` is shared.

## Backend choice: cpal

All device access goes through [cpal](https://crates.io/crates/cpal) 0.18
(the same version this repo's `rodio` in `rust/soundboard` already pulls in).
cpal is the standard low-level cross-platform audio I/O crate in Rust:

| Platform | Backend cpal uses | Needs |
| --- | --- | --- |
| **Ubuntu / Linux** (the focus) | PulseAudio host by default (default `pulseaudio` feature), falling back to ALSA | `libasound2-dev` at build time (for the always-compiled ALSA fallback backend); at run time a PulseAudio/`pipewire-pulse` server to use the PA host, nothing extra otherwise |
| Windows | WASAPI | Nothing beyond Windows itself |

By default the crate enables cpal's `pulseaudio` feature, so when a
PulseAudio server (or PipeWire's `pipewire-pulse`) is running, devices are
enumerated from the server itself — the same list `pactl list sources`
shows, virtual sources included — and cpal falls back to ALSA when no
server answers. On a modern Ubuntu desktop the ALSA `default` capture
device is likewise provided by [PipeWire](https://pipewire.org)
(`pipewire-alsa`) or PulseAudio (`module-alsa`), so audio captured through
ALSA is routed through the desktop sound server too — the selected
microphone in your system settings is the one cpal sees as the default
device. No sound-server configuration is needed in the common case.

Execute all cargo commands from the repository root (`--manifest-path rust/microphone/Cargo.toml`).

Optional cpal hosts for Ubuntu desktops; when a host's server is
available cpal prefers it and falls back to the next one (PipeWire →
PulseAudio → ALSA):

| Feature | Host | Default? | Build-time package (Ubuntu) |
| --- | --- | --- | --- |
| `pulseaudio` | PulseAudio (pure-Rust protocol client; also talks to `pipewire-pulse`) | **yes** | none — cpal 0.18's backend needs no `libpulse-dev` |
| `pipewire` | PipeWire | no | `libpipewire-0.3-dev` |

```sh
cargo build --manifest-path rust/microphone/Cargo.toml --features pipewire            # native PipeWire host instead
cargo build --manifest-path rust/microphone/Cargo.toml --no-default-features          # ALSA-only host
```

With `pulseaudio` on (the default), virtual sources created with `pactl`
— such as the sibling `a4_virtual_mic` crate's `a4_virtual_mic` — appear
in the device list just like `pactl list sources` shows them; there is no
longer any need to enable a feature (or install a `-dev` package) for
that. The ALSA backend is always compiled in as the fallback host, so
`libasound2-dev` remains the only audio build dependency either way.

## Building on Ubuntu

```sh
sudo apt install build-essential pkg-config libasound2-dev
cargo build --manifest-path rust/microphone/Cargo.toml
```

- `libasound2-dev` is the only audio-specific build dependency (cpal's
  ALSA backend — always compiled in as the fallback host — links against
  it through `alsa-sys`; the default `pulseaudio` backend is pure Rust
  and needs no `libpulse-dev`). Runtime ALSA/PipeWire libraries ship
  with Ubuntu.
- A running sound server is needed to actually capture sound on a desktop:
  PipeWire (default on Ubuntu 22.04+) or PulseAudio. Check with
  `pactl list sources` or `pw-cli ls Node`. Headless/server installs
  without a sound server can still capture from a raw ALSA hardware
  device if one is present and free.
- The `build-scripts/Dockerfile` image described in `../build-scripts/README.MD`
  already installs `libasound2-dev` (and `libpulse-dev`, which the
  pure-Rust `pulseaudio` backend no longer needs), so this crate builds
  there as-is.

On Windows, building needs only the usual Rust MSVC toolchain; WASAPI is
part of Windows.

## Usage

Is a microphone there at all?

```rust
use microphone::{default_input_device, has_microphone, list_input_devices};

let devices = list_input_devices()?;      // every input device, default marked
for device in &devices {
    println!("{}{}", device.name, if device.is_default { " (default)" } else { "" });
}

if has_microphone() {
    println!("default mic: {}", default_input_device()?.name);
}
```

Listen briefly and summarize what was heard:

```rust
use microphone::{detect_for, record_for, DEFAULT_THRESHOLD_RMS};
use std::time::Duration;

// 3-second listen; speech_active is true when the RMS level reaches the
// threshold (raise it in a noisy room, lower it for a quiet mic).
let level = detect_for(Duration::from_secs(3), DEFAULT_THRESHOLD_RMS)?;
println!("peak={:.3} rms={:.3} speech={}", level.peak, level.rms, level.speech_active);

// Or keep the raw mono f32 samples (-1.0..=1.0):
let samples = record_for(Duration::from_secs(3))?;
```

Stream chunks as they arrive and track speech/silence live:

```rust
use microphone::{LevelDetector, MicrophoneCapture, DEFAULT_THRESHOLD_RMS};
use std::time::Duration;

let capture = MicrophoneCapture::start()?;   // keeps the stream alive; dropping it stops capture
println!("listening on {:?} @{} Hz", capture.info().device_name, capture.info().sample_rate);

let mut detector = LevelDetector::with_hangover(DEFAULT_THRESHOLD_RMS, 3);
while let Ok(chunk) = capture.recv_timeout(Duration::from_millis(200)) {
    let level = detector.update(&chunk);     // hangover bridges pauses between words
    println!("peak={:.3} rms={:.3} speech={}", level.peak, level.rms, level.speech_active);
}
```

The level math also works on buffers from anywhere (no hardware needed):
`peak_amplitude`, `rms_level`, and `detect_speech(samples, threshold)`
are pure functions over `&[f32]`. Errors are reported as
`microphone::MicrophoneError` — `NoInputDevice` when there is no default
microphone, `DeviceEnumeration`/`DeviceConfig`/`StreamBuild`/`StreamPlay`
for backend failures, `UnsupportedSampleFormat` for exotic device formats.

Play captured audio back through the default speakers as it arrives
(live monitoring — the `microphone_gui` playback checkbox is built on
exactly this loop):

```rust
use microphone::{MicrophoneCapture, SpeakerPlayback};
use std::time::Duration;

let capture = MicrophoneCapture::start()?;
let playback = SpeakerPlayback::start(capture.info().sample_rate)?; // default output device
playback.set_volume(0.5); // 0.0..=1.0, default 1.0
while let Ok(chunk) = capture.recv_timeout(Duration::from_millis(200)) {
    playback.push_chunk(&chunk); // resampled to the output device's rate
}
# Ok::<(), microphone::MicrophoneError>(())
```

**Feedback warning:** playing a live microphone through nearby speakers
feeds the output back into the microphone and can howl loudly — use
headphones for live monitoring.

Notes on behavior:

- Captured audio is always delivered as **mono, normalized `f32`**
  (silence = `0.0`, full scale = `±1.0`): the device stream keeps its
  native sample rate/format/channels, and samples are converted and
  downmixed (channels averaged) in the callback. `CaptureInfo` reports
  the device stream's actual rate/channels/format.
- The receive side is a bounded channel and the audio callback never
  blocks: if the consumer falls behind, excess chunks are dropped
  instead of stalling capture.
- `list_input_devices` does not report ALSA's virtual `null` device (a
  silence generator that exists even with no sound hardware), so a
  headless machine correctly reports no microphone.
- `SpeakerPlayback` buffers at most about a second of resampled audio
  (oldest samples dropped past that, an empty buffer plays silence), so
  a stalled consumer causes a short skip rather than growing lag. The
  resampler (`LinearResampler`) carries its fractional position across
  chunks, so capture and output rates can differ (48 kHz mic, 44.1 kHz
  speakers) with no pitch shift.

## Demo binary

Execute all cargo commands from the repository root (`--manifest-path rust/microphone/Cargo.toml`):

```sh
cargo run --manifest-path rust/microphone/Cargo.toml --release              # list input devices (exit 1 if none found)
cargo run --manifest-path rust/microphone/Cargo.toml --release -- listen    # live peak/rms/speech per chunk, 5 seconds
cargo run --manifest-path rust/microphone/Cargo.toml --release -- listen 10 # ... for 10 seconds
cargo run --manifest-path rust/microphone/Cargo.toml --release -- detect    # 3-second summary (peak/rms/speech)
cargo run --manifest-path rust/microphone/Cargo.toml --release -- detect 5 0.02  # 5 seconds with an RMS threshold of 0.02
```

## UI

`ui/` contains `microphone_ui`, a simple terminal UI built on this
library (device list, live peak/RMS meter, speech indicator). It is
its own Cargo project and a member of the shared workspace rooted at
`rust/microphone/Cargo.toml`, alongside the library and demo binary
above:

```sh
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_ui              # interactive UI
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_ui -- --check   # list devices once; exit 1 if none
```

See [`ui/README.MD`](ui/README.MD) for keys, modes and details.

`gui/` additionally contains `microphone_gui`, a windowed egui front
 end built on the same library (device list, live peak/RMS bars,
level-history graph, speech indicator, threshold slider, and optional
playback of the microphone input through the default speakers). It is its
own Cargo project and a member of the same shared workspace; it does
not modify the terminal UI above, and needs a display plus eframe's
windowing libraries to build/run:

```sh
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_gui              # egui window
cargo run --manifest-path rust/microphone/Cargo.toml -p microphone_gui -- --check   # list devices once; exit 1 if none
```

See [`gui/README.MD`](gui/README.MD) for build dependencies, controls
and details.

`a4_virtual_mic/` additionally contains `a4_virtual_mic`, the
output-side counterpart of the two UIs above: a virtual microphone
that feeds a constant A4 note (440 Hz sine) to any app recording from
it. It creates the virtual device through the sound server
(`module-null-sink` + `module-remap-source` via `pactl`, so it appears
as a normal PulseAudio/PipeWire source named `a4_virtual_mic`) and
streams the generated tone into it with `paplay`; it can also
**listen in on a different microphone and use its output** instead —
`--listen` (or `--mic <source>`) relays a real mic through a
server-side `module-loopback` into the virtual sink, so apps recording
the virtual mic hear that mic. It also has a cpal
speaker fallback and a WAV-export mode. It is its own Cargo project
and a member of the same shared workspace:

```sh
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic              # virtual mic, until q+Enter
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --duration 30   # virtual mic for 30 s
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --listen        # virtual mic fed by the default microphone
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --mic <source>   # …fed by that named microphone
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --check   # pactl/paplay/server report
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- speaker   # play A4 to the speakers instead
```

With the virtual mic running (and `pactl set-default-source
a4_virtual_mic` if you want it as the default), the terminal/gui UIs
above show it as the default microphone with a constant SPEECH-level
meter — a handy hardware-free way to exercise this library. See
[`a4_virtual_mic/README.MD`](a4_virtual_mic/README.MD) for how the
virtual device works, its modes, and Windows limitations.

## Testing

```sh
cargo test --manifest-path rust/microphone/Cargo.toml                 # the microphone library + demo binary
cargo test --manifest-path rust/microphone/Cargo.toml --workspace     # library + the ui/, gui/ and a4_virtual_mic/ crates' tests
```

The tests cover the parts that need no hardware: peak/RMS measurement,
speech detection thresholds, the `LevelDetector` hangover, the
sample-format conversion/downmixing for `i16`/`u8`/`u16`/`f32` input,
the playback `LinearResampler` (equal/down/up rates, chunk-boundary
continuity, zero-rate sanitization) and the playback buffer (volume,
sample sanitization, drop-oldest cap). Device enumeration is
smoke-tested only for "does not panic" — whether a
microphone is found depends on the machine. Actually capturing audio
needs a real microphone and a running sound server; use the demo binary
above to try it on an Ubuntu desktop.

## Troubleshooting

- **`No microphone available` / no devices listed** — no input device is
  visible to ALSA. Check the microphone is connected and enabled in sound
  settings, and that PipeWire/PulseAudio is running
  (`systemctl --user status pipewire pulseaudio`, `pactl list sources`).
  In a container/VM or CI runner there is usually no sound hardware at
  all, so this is the expected result there.
- **ALSA errors on stderr** (`cannot find card '0'`, `Unknown PCM
  default`) — ALSA prints these from its C library when probing devices
  on machines with no sound card (common in CI/containers). They are
  harmless if the application then reports no device; on a desktop with
  a sound server they should not appear.
- **`could not get input device configuration`** — a default device
  exists but cannot be opened for capture (no usable card behind the
  ALSA `default` PCM, a server install without PipeWire/Pulse). Start a
  sound server, or select/set a real capture device as default
  (`pactl set-default-source …`).
- **Everything reads as silence** — wrong source selected, mic muted in
  sound settings, or the level really is below the threshold; lower the
  threshold passed to `detect_for`/`LevelDetector` and re-check with
  `listen` to see the raw peak/RMS numbers.
- **Loud howl/feedback when playing the mic back through speakers** —
  the microphone is hearing its own playback. Use headphones for live
  monitoring, lower the playback volume, or move the microphone away
  from the speakers.
- **Device busy / permission errors on Ubuntu** — another application is
  using the raw ALSA device exclusively, or the user lacks audio
  permission. Going through PipeWire/PulseAudio (the default `default`
  device, or the `pipewire`/`pulseaudio` features) avoids exclusive
  access.
