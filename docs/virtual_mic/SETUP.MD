# Setup Guide: Virtual Microphone Project

This guide explains how to set up the virtual microphone project on Ubuntu/Linux.

## Prerequisites

### Operating System
- Ubuntu 20.04+ or any Linux distribution with PulseAudio or PipeWire

### System Dependencies

Install the required system packages:

```sh
sudo apt update
sudo apt install build-essential cargo rustup pulseaudio-utils libasound2-dev -y
```

### Rust Toolchain

If you don't have Rust installed:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:

```sh
rustc --version
cargo --version
```

### Sound Server

Ensure a sound server is running:

```sh
# Check if PulseAudio is running
pactl info

# Or PipeWire with PulseAudio support
pipewire-pulse start

# If neither is running, start one:
systemctl --user status pipewire
systemctl --user start pipewire
# or
pulseaudio --start
```

## Building the Project

### From Repository Root

```sh
cd /path/to/godot-tetris/godot-tetris
```

### Build All Crates

```sh
cargo build --workspace
# or build individual crates:
cargo build -p microphone
cargo build -p a4_virtual_mic
cargo build -p a4_virtual_mic_gui
cargo build -p soundboard
```

### Build Specific GUI

```sh
# Build the virtual mic GUI
cargo run -p a4_virtual_mic_gui

# Or with specific features
cargo run -p a4_virtual_mic_gui -- --check
```

## Usage Instructions

### Starting the Virtual Microphone (Default Mode)

```sh
# From the microphone directory
cargo run -p a4_virtual_mic
```

This creates the virtual microphone, streams A4 (440 Hz) into it, and waits.
- Press `q` + Enter to stop
- Or use `--duration 30` for a 30-second run

### Starting with Real Microphone Passthrough

```sh
# Listen to the default microphone
cargo run -p a4_virtual_mic -- --listen

# Listen to a specific named microphone
cargo run -p a4_virtual_mic -- --mic alsa_input.pci.hd_audio_codec-analog-stereo
```

### Using the GUI (egui Window)

```sh
# Launch the graphical interface
cargo run -p a4_virtual_mic_gui
```

The GUI provides:
- **Create virtual mic** button — loads `module-null-sink` and `module-remap-source`
- **Start A4 stream** button — plays 440 Hz into the virtual sink
- **Stop listening** / **Start listening** — switches between A4 tone and real mic passthrough
- **Play to speakers** — plays A4 through your default output device
- **Amplitude slider** — adjusts the tone volume (0.0 to 1.0)
- **Microphone source field** — type a source name from `pactl list sources short`
- **Refresh status** — re-checks system status
- **System status display** — shows pactl/paplay/server/source presence

### Checking System Status

```sh
# Quick status check
cargo run -p a4_virtual_mic_gui -- --check

# Or just the CLI check
cargo run -p a4_virtual_mic -- --check
```

Output shows:
- `pactl: available` / `MISSING`
- `paplay: available` / `MISSING`
- `server: reachable` / `NOT reachable`
- Virtual source presence: `yes` / `not loaded`

### Using the Soundboard

```sh
# Play a melody
cargo run -p soundboard

# Play All Star opening
cargo run -p soundboard -- --all-star

# Write a WAV file
cargo run -p soundboard -- --twinkle_twinkle_twinkle.wav
```

### Using the Terminal Microphone UI

```sh
# Interactive terminal UI
cargo run -p microphone_ui

# Check for microphone
cargo run -p microphone_ui -- --check
```

## Troubleshooting

### Common Issues

| Problem | Solution |
|---------|----------|
| `could not run pactl` | Install: `sudo apt install pulseaudio-utils` |
| `Module initialization failed` | Check description sanitization — descriptions with spaces fail; the crate sanitizes these |
| `Virtual microphone not in app's device list` | Run `pactl list sources short | grep a4_virtual_mic` to verify. Select `a4_virtual_mic` (not `.monitor` or sink) in your app. |
| `Silence in recording app` | Ensure you selected `a4_virtual_mic` source, not its `.monitor`. Check with `pavucontrol`. |
| `Tone audible through speakers` | This is expected in `speaker` mode only. In virtual mode, tone goes to null sink. |
| `Leftover virtual microphone after crash` | Unload with: `cargo run -p a4_virtual_mic -- --stop` |
| `--listen` says chosen mic is virtual mic itself | Run `--stop` first, then name a real microphone explicitly with `--mic <source>` |
| `Relayed microphone is silent` | Check: `--check` output, chosen source with `pactl list sources short`, and if source is muted (`pactl get-source-mute <source>`) |

### Verifying the Setup Works

```sh
# 1. Check system status
cargo run -p a4_virtual_mic -- --check

# 2. Create the virtual microphone
cargo run -p a4_virtual_mic

# 3. Verify source appears
pactl list sources short | grep a4_virtual_mic

# 4. In your recording app (browser, Discord, etc.)
#    Select "A4 Virtual Microphone" as input

# 5. Verify audio is flowing
#    Listen for 440 Hz tone, or speak into your real mic if using --listen
```

### Cleaning Up

If the virtual microphone was left loaded after a crashed process:

```sh
# Unload all virtual mic modules
cargo run -p a4_virtual_mic -- --stop
```

Or manually:

```sh
pactl list modules short | grep a4_virtual_mic
# Then: pactl unload-module <id> for each listed module