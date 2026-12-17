# Troubleshooting Guide: Virtual Microphone Project

This guide covers the most common issues encountered when setting up and using the virtual microphone project.

## Issue 1: `could not run pactl`

**Symptom:** `could not run pactl ...` error message, exit code 1.

**Cause:** The `pactl` executable is not installed or not in the PATH.

**Solution:**

```sh
# Install on Ubuntu/Debian
sudo apt install pulseaudio-utils

# On other distributions, check your package manager
# e.g., Fedora: sudo dnf install pulseaudio-utils
# e.g., Arch: sudo pacman -S pulseaudio-utils
```

Verify after installing:

```sh
pactl --version
paplay --version
```

## Issue 2: `Module initialization failed`

**Symptom:** `could not create virtual mic: Module initialization failed`

**Cause:** The description string passed to `pactl load-module module-null-sink` contains characters (spaces, commas, quotes) that PulseAudio/PipeWire cannot parse.

**Solution:** The crate automatically sanitizes descriptions, but if you're using custom descriptions:

- Avoid spaces in descriptions, OR
- Use the crate's `pactl_safe_description()` function, which converts spaces/commas/quotes to underscores

The default description is already sanitized: `A4_Virtual_Microphone` (spaces replaced with underscores).

Verify with:

```sh
pactl list modules short | grep module-null-sink
```

## Issue 3: "Virtual microphone not in app's device list"

**Symptom:** The virtual microphone appears in no recording application's input device list.

**Possible Causes and Solutions:**

| Cause | Solution |
|-------|----------|
| Selected wrong device in app | Ensure you select **`a4_virtual_mic`** source (the new microphone), NOT the `.monitor` sibling or the sink. Use: `pactl list sources short | grep a4_virtual_mic` |
| Audio app is ALSA-only | Some ALSA-only apps only see the default device. Run: `pactl set-default-source a4_virtual_mic` to make it the default. |
| Virtual mic not loaded | Run: `cargo run -p a4_virtual_mic` to create it, then verify with `pactl list sources short | grep a4_virtual_mic` |
| Description conflict | Another device already owns the name `a4_virtual_mic`. Run `--stop` to unload it, then restart. |

Verify the source appears:

```sh
pactl list sources short | grep a4_virtual_mic
```

Expected output (example):

```
21381. a4_virtual_mic       A4_Virtual_Microphone     s32le 48000Hz 1ch
```

## Issue 4: Silence in recording app

**Symptom:** Recording app hears silence instead of A4 tone.

**Possible Causes and Solutions:**

| Cause | Solution |
|-------|----------|
| Wrong source selected | In your app, select `a4_virtual_mic`, not `a4_virtual_mic.2` or the sink |
| App muted the source | Check with: `pactl get-source-mute a4_virtual_mic`. Set to false: `pactl set-source-mute a4_virtual_mic false` |
| Virtual mic was stopped | Watch for "stopped and unloaded" line in the CLI output. Restart with `cargo run -p a4_virtual_mic` |
| `paplay` played without `--device` | Ensure `paplay` uses `--device=a4_virtual_mic_sink`. Without it, plays to default sink (speakers) |
| Default source not set | After starting, optionally: `pactl set-default-source a4_virtual_mic` |

Verify audio is flowing:

```sh
timeout -s INT 3 parec --device=a4_virtual_mic --format=s16le --rate=48000 --channels=1 > /tmp/a4.raw
```

## Issue 5: `Tone audible through the speakers`

**Symptom:** You hear the A4 tone coming from your speakers/headphones.

**Expected Behavior:** In virtual mode, the tone goes to the null sink (inaudible). If you hear it, something is misconfigured.

**Possible Causes:**

| Cause | Solution |
|-------|----------|
| `paplay` without `--device` | Use: `paplay --device=a4_virtual_mic_sink <file>` to play into the virtual sink |
| Default sink routed to outputs | Check with `pactl list sinks short` and ensure the null sink isn't routed to real outputs |
| Accidentally in speaker mode | The `speaker` mode explicitly plays to speakers via cpal. Use `cargo run -p a4_virtual_mic` for virtual mode |

**In virtual mode, silence is expected.** If you want to hear the tone, use speaker mode: `cargo run -p a4_virtual_mic -- speaker`.

## Issue 6: `--listen` says chosen mic is the virtual mic itself

**Symptom:** Starting with `--listen` reports that the chosen source is the virtual microphone, which causes a feedback loop error.

**Cause:** The server's default source *is* `a4_virtual_mic` (perhaps from a previous run that didn't clean up, or `pactl set-default-source a4_virtual_mic` was run).

**Solution:**

```sh
# 1. Stop any existing virtual mic
cargo run -p a4_virtual_mic -- --stop

# 2. Name a real microphone explicitly
cargo run -p a4_virtual_mic -- --mic "Real Microphone Name"

# To find real microphone names:
pactl list sources short
```

## Issue 7: Relaysed microphone is silent or wrong mic is heard

**Symptom:** The virtual mic carries audio, but it's the wrong microphone or the audio is very quiet.

**Possible Causes and Solutions:**

| Cause | Solution |
|-------|----------|
| Wrong source chosen | Run `--check` to see the default `--listen` target, or `pactl list sources short` to list available sources |
| Chosen source is muted | Unmute: `pactl set-source-mute <source_name> false` |
| Sample format mismatch | The virtual mic uses float32le; most apps handle this, but some ALSA apps may need `pactl set-default-source` |
| Loopback latency too low/high | Default is 50ms; adjust if needed with custom `MicPassthrough::start` call |

Verify which source was chosen:

```sh
# From --check output
cargo run -p a4_virtual_mic -- --check

# List all sources
pactl list sources short
```

Also check the live loopback:

```sh
pactl list modules short | grep loopback
```

## Issue 8: Leftover virtual microphone after Ctrl-C / closed terminal

**Symptom:** After killing the process or closing the terminal, the virtual microphone remains available (or disappears from the list but apps using it fail).

**Solution:**

```sh
# Clean up leftover modules
cargo run -p a4_virtual_mic -- --stop
```

If that doesn't work, find and unload manually:

```sh
pactl list modules short | grep a4_virtual_mic
# Then: pactl unload-module <module_id>
```

The `--stop` command searches for modules by configured names and unloads them properly.

## Issue 9: High DPI / scaling issues on the GUI

**Symptom:** The egui GUI looks too small or too large, or controls overlap.

**Solution:** Adjust the viewport size in the GUI code:

```rust
// In a4_virtual_mic/gui/src/main.rs, run_gui() function:
let options = eframe::NativeOptions {
    viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(540.0, 520.0)),
    ..Default::default()
};
```

You can also adjust system display scaling settings.

## Issue 10: Docker/container setup problems

**Symptom:** Build or run fails inside a Docker container.

**Causes and Solutions:**

| Problem | Solution |
|---------|----------|
| Missing `pactl`/`paplay` | Add `pulseaudio-utils` to the Dockerfile |
| Missing ALSA libraries | Add `libasound2-dev` to the Dockerfile |
| Sound server not running in container | Run PulseAudio in container or use `--no-default-features` for ALSA-only |
| GUI cannot display | Use X11 forwarding or headless mode (`--check`) |

**Sample Dockerfile:**

```dockerfile
FROM ubuntu:22.04

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        build-essential \
        cargo \
        rustup \
        pulseaudio-utils \
        libasound2-dev \
    && rm -rf /var/lib/apt/lists/*

# Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Copy project
WORKDIR /app
COPY . .

# Build
RUN . $HOME/.cargo/env && cargo build --release -p a4_virtual_mic_gui

CMD ["./target/release/a4_virtual_mic_gui"]
```

## Getting Further Help

If your issue isn't covered here:

1. Run `cargo run -p a4_virtual_mic -- --check` and report the full output
2. Run `pactl list modules short` and `pactl list sources short` and report the output
3. Check the event log in the GUI for error messages
4. Search for your error in the `a4_virtual_mic` crate docs

You can also open an issue in the repository with the full output of `--check` and your system configuration.