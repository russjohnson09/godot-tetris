# a4_virtual_mic

A Rust project that **acts as a new microphone input**: it creates a
virtual microphone device and feeds it a **constant A4 note** (440 Hz
sine wave), so any application recording audio can select the virtual
mic and will hear a steady A4 tone. Alternatively, it can **listen in
on a different (real) microphone and use that microphone's output** as
the virtual mic's feed (`--listen` / `--mic`), so apps recording the
virtual mic hear the real mic relayed through it.

This is the output-side counterpart of the sibling
[`microphone`](../README.MD) library (which *reads* microphones): this
crate *is* one, mainly to test/demonstrate microphone handling without
needing to hum, play an instrument, or stand next to a speaker.

It is its own Cargo project (`a4_virtual_mic/Cargo.toml`, library +
binary `a4_virtual_mic`) and a member of the shared workspace rooted at
`../Cargo.toml` together with the `microphone` library, `microphone_ui`
and `microphone_gui` — the same layout as `../ui/` and `../gui/`.

## How the virtual microphone works

A user-mode program cannot invent a hardware microphone, but it can ask
the desktop sound server — **PulseAudio**, or **PipeWire**'s
PulseAudio-compatible server (`pipewire-pulse`, the default on modern
Ubuntu) — for a virtual device. This crate uses the standard recipe
(see `man pulseaudio-modules`):

```text
                    paplay --device=a4_virtual_mic_sink
  ToneGenerator  ───────────────────────────────▶  ┌──────────────────┐
  (440 Hz sine,   this crate streams raw float32le  │  null sink       │
   generated       samples into the sink named      │  a4_virtual_mic_ │
   in Rust)        a4_virtual_mic_sink              │  sink            │
                                                    └────────┬─────────┘
                                              monitor output │
                                                    ┌────────▼─────────┐
                                                    │ remap-source     │
                                                    │ a4_virtual_mic   │──▶ apps record
                                                    │ "A4 Virtual      │    from this
                                                    │  Microphone"     │    source and
                                                    └──────────────────┘    hear A4
```

1. `pactl load-module module-null-sink sink_name=a4_virtual_mic_sink …`
   creates a silent sink. Anything played into it is normally discarded.
2. `pactl load-module module-remap-source master=a4_virtual_mic_sink.monitor source_name=a4_virtual_mic …`
   publishes that sink's monitor as a new microphone (source) named
   `a4_virtual_mic`. Whatever is played into the sink appears on the
   source. The sink and source names deliberately differ: PulseAudio
   keeps sink/source names in one namespace, so identical names make
   the server rename the source to `a4_virtual_mic.2`.
3. The crate streams generated A4 samples into the sink with
   `paplay --raw --format=float32le --rate=48000 --channels=1 --device=a4_virtual_mic_sink`.

4. *(Passthrough mode, instead of step 3)* `pactl load-module module-loopback source=<microphone> sink=a4_virtual_mic_sink latency_msec=50`
   asks the server to copy a real microphone's output straight into
   the sink, so the virtual source publishes that microphone. The
   source defaults to the server's default source (`pactl info`) and
   can be named explicitly (`--mic <source>`). Naming the virtual
   microphone itself (or having it set as the server default) is
   rejected — it would feed the virtual mic's own output back into
   itself. The relay is server-side, so no capture process, resampling
   or format conversion is involved; unloading the loopback module
   stops it.

`pactl` and `paplay` both come from the Ubuntu package
`pulseaudio-utils` and talk to either a PulseAudio or a
`pipewire-pulse` server. The description is passed as
`device.description=A4_Virtual_Microphone`: descriptions with spaces
fail with "Module initialization failed" because `pactl` serializes
module arguments space-separated (verified against PulseAudio 17 —
quoting does not survive), so the crate sanitizes spaces/commas/quotes
to `_` in the arguments it builds.

Building additionally needs `libasound2-dev` (cpal, for the speaker
fallback), same as the `microphone` library:

```sh
sudo apt install pulseaudio-utils libasound2-dev
```

## Building and running

```sh
# From the repository root:
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic                          # virtual mic until q+Enter
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --duration 30         # virtual mic for 30 s, then unload
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --listen               # virtual mic fed by the default microphone instead of A4
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --mic alsa_input.pci.hd_audio_codec-analog-stereo  # …fed by that named microphone
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- listen --duration 30  # same as --listen, as a subcommand
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --amplitude 0.25       # quieter tone (peak 0.25)
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --check                # pactl/paplay/server/virtual-mic report
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- --stop                 # unload a leftover virtual mic
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- speaker [--duration 5] # play A4 to the speakers instead
cargo run --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic -- wav [a4.wav] [--seconds 5]  # write an A4 WAV file

# Or from rust/microphone/a4_virtual_mic/:
cargo run --manifest-path Cargo.toml -- --duration 30
```

Default run: creates the virtual microphone, prints the module indices
and how to verify/select it, streams A4, and waits. Press `q` + Enter
(stdin EOF also stops it), or give `--duration` for a self-stopping run.
On exit it stops the `paplay` feeder and unloads both modules, so the
virtual microphone disappears again. If the process is killed (Ctrl-C,
closed terminal), the modules stay loaded in the server — remove them
later with `a4_virtual_mic --stop`, which unloads them by name.

With `--listen` (alias `--mic <source>`, or the `listen` subcommand)
the virtual mic is fed by a real microphone instead of the tone: it
relays the server's default source, or the `pactl list sources short`
source named by `--mic`, via a server-side `module-loopback` into the
virtual sink. On exit the loopback is unloaded first, then the virtual
mic. `--check` reports which microphone `--listen` would relay by
default.

`--check` exits `0` when `pactl` exists and a sound server answers, `1`
otherwise (same convention as the microphone UIs). It also reports
whether the virtual microphone is currently loaded.

## Using the virtual microphone

1. Start it: `cargo run -p a4_virtual_mic`
2. In the recording app (browser, Discord, Audacity, `parecord`, …)
   select the input device named **A4_Virtual_Microphone**
   (source name `a4_virtual_mic`) — or look for it with:

   ```sh
   pactl list sources short | grep a4_virtual_mic
   ```

3. Record / watch the level meter: you will see a constant 440 Hz tone
   at the configured amplitude (default peak `0.50`, RMS ≈ `0.35`).

To instead relay a real microphone through the virtual mic (e.g. to
feed a chosen mic to an app that can only pick certain devices, or to
process it downstream from one stable virtual device): start with
`--listen` or `--mic <source>` as above, then select
**A4_Virtual_Microphone** as before — it now carries that microphone's
live output. Verify what is being relayed with
`pactl list modules short | grep loopback`, and stop the relay (and
the virtual mic) with `q` as usual.

Verify it from the command line (the virtual source is a normal
PulseAudio/PipeWire source):

```sh
timeout -s INT 3 parec --device=a4_virtual_mic --format=s16le --rate=48000 --channels=1 > /tmp/a4.raw
# analyse /tmp/a4.raw: expect a 440 Hz sine at peak ≈ 0.5 — exactly what
# was verified end-to-end for this crate (measured 439.8 Hz, peak 0.500)
```

With the sibling tools in this repo: after
`pactl set-default-source a4_virtual_mic`, the ALSA/PipeWire default
capture device *is* the virtual microphone, so
`cargo run -p microphone_ui` / `cargo run -p microphone_gui`
(`cargo run -- listen` on the library demo binary too) list it as the
default microphone and show a constant SPEECH-level meter while
`a4_virtual_mic` is running.

## Modes

| Mode | What it does |
| --- | --- |
| *(default)* `--duration`, `--amplitude` | Virtual microphone as above (unlimited until `q`, or `--duration` seconds). |
| `--listen` / `listen [--mic <source>] [--duration N]` | Virtual microphone fed by a real microphone: `--listen` relays the server's default source, `--mic <source>` (alias `--source`) relays the named `pactl` source, via a `module-loopback` into the virtual sink instead of the A4 `paplay` stream. Naming the virtual mic itself is rejected to avoid feedback. The egui GUI (`a4_virtual_mic_gui`) has the same choice as a text field + Start/Stop listening button. |
| `speaker` | No virtual device: plays constant A4 to the default output device (speakers) via cpal, for `--duration` seconds (default 10). A real microphone nearby picks it up acoustically. Works on any platform, which makes it the Windows fallback (see below). |
| `wav [path] [--seconds N] [--amplitude A]` | Writes the tone as a 16-bit mono WAV (default `a4.wav`, 5 s, 48 kHz). Play it into the virtual sink with any player, e.g. `paplay --device=a4_virtual_mic_sink a4.wav` (loop it with your player's repeat option). Works with no audio hardware at all. |
| `--check` | Prints pactl/paplay presence, sound-server reachability, and whether the virtual microphone is loaded; exits 1 when the server/tools are missing. |
| `--stop` | Finds the virtual-mic modules in `pactl list modules short` (by configured names) and unloads them, source before sink. For cleaning up after a killed run. |

## Library usage

The crate is built as both a shared library (`cdylib`) and a normal
Rust library (`rlib`), like `microphone`/`soundboard`.

```rust
use a4_virtual_mic::{generate_a4, ToneGenerator, estimate_frequency};

// Pure tone generation (no hardware needed), phase-continuous across chunks:
let mut tone = ToneGenerator::a4(48_000, 0.5);
let mut chunk = [0.0f32; 480];            // 10 ms at 48 kHz
tone.fill(&mut chunk);
assert!((estimate_frequency(&generate_a4(48_000, 0.5, 48_000), 48_000) - 440.0).abs() < 5.0);

// Create the virtual microphone and stream into it:
use a4_virtual_mic::{A4PaplayPlayer, MicPassthrough, VirtualMicConfig, VirtualMicrophone};
let config = VirtualMicConfig::default();
let mic = VirtualMicrophone::create(&config)?;
let player = A4PaplayPlayer::to_sink(Some(&config.sink_name), 48_000, 0.5)?;
// … apps now record constant A4 from config.source_name …
player.stop()?;

// …or listen in on a different microphone and use its output instead:
let relay = MicPassthrough::start_from_default(&config, None)?; // server default mic
// let relay = MicPassthrough::start_from_default(&config, Some("alsa_input.usb..."))?;
println!("virtual mic now carries microphone {:?}", relay.source_name());
relay.stop()?;

mic.stop()?;   // unloads both modules
# Ok::<(), a4_virtual_mic::VirtualMicError>(())
```

Key APIs: `ToneGenerator` (continuous sine, `fill`/`fill_interleaved`),
`generate_tone`/`generate_a4`, `estimate_frequency` (zero-crossing
check), `a4_wav_bytes`, `VirtualMicConfig` (names + pure `pactl`
argument builders), `VirtualMicrophone::create`/`stop`,
`unload_virtual_mic_modules` (cleanup by name), `A4PaplayPlayer`
(the `paplay` feeder thread), `A4Speaker` (cpal speaker fallback), and
`MicPassthrough` (the `module-loopback` relay listening in on a real
microphone, with `start_from_default`/`resolve_passthrough_source`/
`default_source`/`list_source_names` helpers for choosing which one).
Errors are `a4_virtual_mic::VirtualMicError` — `PactlNotFound` /
`PaplayNotFound` when the tools are missing, `CommandFailed` (with the
server's stderr text) when a module load is rejected,
`UnsupportedPlatform` off Unix, `NoMicrophoneSource` /
`InvalidPassthroughSource` when no (or a self-referential) microphone
can be relayed, and cpal-flavored variants for the
speaker mode. Nothing panics on missing hardware/tools.

## Platform notes

- **Ubuntu/Linux (the focus):** works with PulseAudio and with
  PipeWire's `pipewire-pulse` (both provide the `pactl`/`paplay`
  interface). Needs a running sound server for the virtual device;
  `--check` tells you if there is one. Headless/CI machines without a
  server get clean errors, and `wav` mode still works.
- **Windows:** a true virtual microphone requires a signed
  virtual-audio-cable kernel driver (the VB-CABLE category of driver);
  a user-mode Rust program cannot register a new system microphone.
  There, use `speaker` mode (tone through the default output device,
  picked up by a real mic) or `wav` mode (feed the file to any virtual
  cable you have installed). `VirtualMicrophone::create` reports
  `UnsupportedPlatform` instead of failing obscurely.

## Testing

```sh
cargo test --manifest-path rust/microphone/Cargo.toml -p a4_virtual_mic
cargo test --manifest-path rust/microphone/Cargo.toml --workspace
```

The unit tests need no audio hardware or sound server: tone frequency
(440 Hz via zero-crossing estimate), amplitude/RMS, phase continuity
across chunks, interleaved filling, parameter sanitization, WAV
header/samples, `f32le` encoding, `pactl` argument construction
(including the description sanitization), `pactl list` output parsing,
passthrough source resolution (requested vs. server default, and
rejection of the virtual mic itself), loopback module arguments and
their priority in `--stop` cleanup, and clean-error smoke tests for
`pactl`/`paplay`/speaker paths.

The virtual-device path itself was verified end-to-end against a real
PulseAudio 17 server: the source `a4_virtual_mic` appears in
`pactl list sources short`, recording it with `parec` yields a
439.8 Hz sine at peak 0.500, `--duration`/`q` shutdown and `--stop`
unload both modules, and `speaker`/`wav` modes produce the same tone
through their respective paths.

## Troubleshooting

- **`could not run pactl … sudo apt install pulseaudio-utils`** — the
  tools are missing; install the package (it provides both `pactl` and
  `paplay`). On older Ubuntu the package may be `pulseaudio-utils`
  under a PipeWire install; some setups ship them with `pipewire-pulse`.
- **`Module initialization failed` when loading the modules** — usually
  a server that doesn't implement `module-null-sink`/
  `module-remap-source` (very old PipeWire `pipewire-pulse`), or the
  description problem handled by `pactl_safe_description`. Check with
  `pactl list modules short` whether anything was left half-loaded and
  remove it with `a4_virtual_mic --stop`.
- **Virtual microphone not in the app's device list** — the app must
  enumerate PulseAudio/PipeWire sources (browsers, Electron apps,
  `parec`/`ffmpeg -f pulse` do). ALSA-only apps see it only via the
  default device after `pactl set-default-source a4_virtual_mic` (or
  when PipeWire's ALSA plugin routes `default` to it). Confirm with
  `pactl list sources short`.
- **`a4_virtual_mic.2` instead of `a4_virtual_mic`** — another device
  already owns the name `a4_virtual_mic` (e.g. a leftover sink with
  that name). Run `--stop`, close apps using it, and start again; the
  defaults use distinct sink/source names to avoid this.
- **Silence in the recording app** — wrong source selected (pick
  `a4_virtual_mic`, not its `.monitor` sibling or the sink), the app
  muted the source in `pavucontrol`, or `a4_virtual_mic` was stopped
  (watch for its "stopped and unloaded" line). `--check` shows whether
  the virtual microphone is currently loaded.
- **Tone audible through the speakers** — expected only in `speaker`
  mode. In virtual mode the tone goes to the null sink (inaudible);
  if you hear it, a `paplay` without `--device` is playing somewhere,
  or your server routed the null sink to real outputs.
- **Leftover virtual microphone after Ctrl-C / closed terminal** —
  `cargo run -p a4_virtual_mic -- --stop` unloads it by name.
- **`--listen` says the chosen microphone is the virtual mic itself** —
  the server's default source *is* `a4_virtual_mic` (e.g. after
  `pactl set-default-source a4_virtual_mic`), so relaying it would loop
  its own output back into itself. Name the real microphone explicitly
  with `--mic <source>` instead.
- **Relayed microphone is silent, or the wrong mic is heard** — check
  which source was chosen: `--check` prints the default `--listen`
  target, `pactl list modules short | grep loopback` shows the live
  relay's `source=…`, and `pactl list sources short` lists what can be
  named with `--mic`. Also confirm that source is not muted
  (`pactl get-source-mute <source>`).
