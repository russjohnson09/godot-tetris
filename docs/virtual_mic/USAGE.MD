# Usage Guide: Virtual Microphone Project

This guide explains how to use each mode of the virtual microphone project.

## Modes

### 1. Default Mode: Virtual Microphone with Constant A4

```sh
# Start the virtual mic (A4 tone), wait until 'q' + Enter or Ctrl-C
cargo run -p a4_virtual_mic

# Start with a 30-second duration
cargo run -p a4_virtual_mic -- --duration 30

# Start quieter (peak 0.25)
cargo run -p a4_virtual_mic -- --amplitude 0.25
```

**What happens:**
- Creates virtual sink `a4_virtual_mic_sink` via `module-null-sink`
- Creates virtual source `a4_virtual_mic` (displayed as "A4 Virtual Microphone") via `module-remap-source`
- Streams constant 440 Hz sine (A4) into the sink via `paplay`
- On exit, unloads both modules

**To use in a recording app:**
1. Select "A4 Virtual Microphone" as input
2. You will hear a constant A4 tone

### 2. Passthrough Mode: Virtual Microphone Fed by a Real Microphone

```sh
# Relay the server's default microphone
cargo run -p a4_virtual_mic -- --listen

# Relay a named microphone
cargo run -p a4_virtual_mic -- --mic alsa_input.pci.hd_audio_codec-analog-stereo
```

**What happens:**
- Creates the same virtual sink/source pair
- Loads a `module-loopback` that copies the chosen microphone's output into the virtual sink
- The virtual source publishes the real microphone's audio

**To use in a recording app:**
1. Select "A4 Virtual Microphone" as input
2. You will hear the real microphone's audio (with slight latency)

**Notes:**
- The relay is server-side; no capture process is involved
- The chosen source defaults to the server's default source; can be overridden with `--mic <source>`
- The virtual mic itself cannot be the relay source (avoids feedback loop)

### 3. Speaker Mode: Play A4 to Speakers

```sh
# Play A4 to the default output device for 10 seconds
cargo run -p a4_virtual_mic -- speaker

# Play for 5 seconds
cargo run -p a4_virtual_mic -- speaker --duration 5
```

**Use case:** Testing without sound server modules. A real microphone nearby will pick up the tone acoustically.

### 4. WAV Mode: Export the A4 Tone as a WAV File

```sh
# Write a4.wav (5 seconds, 48 kHz, 16-bit mono)
cargo run -p a4_virtual_mic -- wav

# Write to a specific path with a different duration
cargo run -p a4_virtual_mic -- wav my-tone.wav --seconds 3
```

**To play into the virtual sink:**
```sh
paplay --device=a4_virtual_mic_sink my-tone.wav
```

### 5. Status Check Mode

```sh
# Print system status report
cargo run -p a4_virtual_mic -- --check
```

**Exit codes:** `0` when pactl and server are available; `1` otherwise.

**Output:**
```
pactl:    available
paplay:   available
server:   reachable (pactl info ok)
virtual microphone 'A4 Virtual Microphone': not loaded (run without --check to create it)
microphone `--listen` would relay by default: alsa_input.pci...
tone:     constant A4 (440 Hz sine, 48000 Hz, amplitude 0.50)
```

### 6. Stop Mode (Cleanup)

```sh
# Unload leftover virtual mic modules (by name)
cargo run -p a4_virtual_mic -- --stop
```

Useful after a killed run or crash.

## GUI Usage (`a4_virtual_mic_gui`)

Launch the egui window:

```sh
cargo run -p a4_virtual_mic_gui
```

Or run the one-shot check:

```sh
cargo run -p a4_virtual_mic_gui -- --check
```

### GUI Controls

| Button/Control | Action |
|----------------|--------|
| Create virtual mic | Loads `module-null-sink` + `module-remap-source` |
| Unload virtual mic | Unloads both modules |
| Start A4 stream / Stop A4 stream | Starts/stops streaming A4 into the virtual sink |
| Start listening / Stop listening | Toggles mic passthrough (relays a microphone into the virtual sink) |
| Play to speakers / Stop speakers | Toggles speaker fallback playback |
| Amplitude slider | Adjusts A4 tone amplitude (0.0–1.0) |
| Microphone source field | Text field for source name (empty = server default) |
| Refresh status | Re-checks pactl/paplay/server/source presence |

**Rules:**
- Only one feed at a time: starting A4 stream stops mic passthrough, and vice versa.
- The virtual mic is created automatically when starting a stream or listening.
- All status feedback is shown in an event log.

### Terminal UI (`microphone_ui`)

```sh
# Interactive terminal UI
cargo run -p microphone_ui

# Check for input devices
cargo run -p microphone_ui -- --check
```

Keys:
- `l` — start/stop listening
- `r` — refresh device list
- `+`/`-` — raise/lower RMS speech threshold
- `/` — search devices
- `h` — toggle help
- `q` — quit

Shows a peak/RMS meter, speech/quiet indicator, and level history graph for the selected microphone.

### egui Microphone GUI (`microphone_gui`)

```sh
# Launch the egui GUI for the microphone library
cargo run -p microphone_gui
```

Provides device enumeration, live level graph, speech threshold control, and optional speaker playback of the captured audio.

## Soundboard Usage

The soundboard is a separate crate that can be used standalone or integrated into the virtual mic GUI (planned).

### Play a built-in melody

```sh
cargo run -p soundboard
cargo run -p soundboard -- --all-star
cargo run -p soundboard -- --ode
```

### Play a custom note sheet

```sh
cargo run -p soundboard -- notes/my-song.tsv
```

### Write a WAV file

```sh
cargo run -p soundboard -- --twinkle_twinkle my.wav
```

### Available built-in tunes

- Twinkle Twinkle Little Star
- All Star (opening phrase)
- Mary Had a Little Lamb
- Ode to Joy
- Freak on a Leash
- Funkytown (synth riff)
- You Win (original quiet jingle)

## Verifying Audio

After starting the virtual mic (default mode), verify from the command line:

```sh
timeout -s INT 3 parec --device=a4_virtual_mic --format=s16le --rate=48000 --channels=1 > /tmp/a4.raw
```

The captured audio should be a 440 Hz sine at peak ≈ 0.5.

To analyze frequency:

```sh
# Using estimate_frequency from the library (in a test or small program)
use a4_virtual_mic::estimate_frequency;
```

## Common Scenarios

### Scenario: Use the virtual mic as default for all apps

```sh
# Set the virtual source as the default source
pactl set-default-source a4_virtual_mic
```

Then apps using the default capture device will use the virtual mic.

### Scenario: Relay my microphone into the virtual mic

```sh
# In one terminal, start the virtual mic with --listen (relays default mic)
cargo run -p a4_virtual_mic -- --listen
```

In another app, select "A4 Virtual Microphone" as input; it will hear your default microphone.