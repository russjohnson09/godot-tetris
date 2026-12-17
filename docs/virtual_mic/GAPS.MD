# Gap Analysis: Virtual Microphone Project

This document identifies gaps between the current implementation and the goal of a browser-accessible virtual microphone with GUI amplitude wave, microphone input, and soundboard support.

## Goal Requirements

The desired system must:
1. Provide a virtual microphone input available for Google Meetings in a browser
2. Have a GUI displaying a simple amplitude wave of audio currently sent as output
3. Allow input from another microphone
4. Include a soundboard
5. Be written entirely in Rust

## Current Implementation Status

### What Exists (Already Built)

| Component | Status | Notes |
|-----------|--------|-------|
| Microphone enumeration | ✅ Complete | `list_input_devices()` in `microphone` crate |
| Audio capture | ✅ Complete | `MicrophoneCapture` in `microphone` crate |
| Level detection | ✅ Complete | `LevelDetector` in `microphone` crate |
| Virtual microphone creation | ✅ Complete | `module-null-sink` + `module-remap-source` via `pactl` |
| A4 tone generation | ✅ Complete | `ToneGenerator` (440 Hz sine wave) |
| Tone streaming | ✅ Complete | `A4PaplayPlayer` streams to virtual sink |
| Microphone passthrough | ✅ Complete | `MicPassthrough` via `module-loopback` |
| Speaker fallback | ✅ Complete | `A4Speaker` via cpal |
| WAV export | ✅ Complete | `a4_wav_bytes()` generates 16-bit PCM WAV |
| egui GUI (virtual mic) | ✅ Complete | `a4_virtual_mic_gui` with controls |
| egui GUI (mic monitor) | ✅ Complete | `microphone_gui` with level graph |
| Terminal UI | ✅ Complete | `microphone_ui` with meter |
| Soundboard library | ✅ Complete | `soundboard` crate with melodies |
| Soundboard CLI | ✅ Complete | Play melodies or write WAV files |

### What's Missing (Gaps)

#### Gap 1: No Browser Accessibility (Critical)

**Status:** Not implemented at all.

**Why it matters:** The goal is for this virtual microphone to be available in Google Meetings running in a browser. Currently, there is no way for a browser to access the virtual microphone through this project's code directly — it relies on PulseAudio/PipeWire creating a system-level virtual source, which browsers can then select from their device picker. However, there is no web interface or WebAssembly build to make the project itself browser-accessible.

**Required work:**
- WebAssembly build target (`wasm32-unknown-unknown`) for the core library
- Web-based GUI (egui-web or alternative)
- HTTP server or WebSocket for remote control
- Browser-compatible audio context integration

#### Gap 2: No Amplitude Wave Visualization in GUI (Critical)

**Status:** Not implemented in `a4_virtual_mic_gui`.

**Why it matters:** The requirement specifies a GUI that "displays a simple amplitude wave that is currently sent as output." The current `a4_virtual_mic_gui` shows status text, buttons, sliders, and system checks, but does not draw a real-time amplitude wave or waveform of the audio being sent to the virtual sink.

**Required work:**
- Add real-time waveform/amplitude visualization to `a4_virtual_mic_gui`
- Sample audio levels from the streaming pipeline
- Draw waveform using egui's painter
- Show peak and RMS values alongside the wave

#### Gap 3: No Soundboard Integration in Virtual Mic GUI (Critical)

**Status:** Not implemented. `a4_virtual_mic_gui` does not use the `soundboard` crate at all.

**Why it matters:** The requirement specifies that the input should "allow for another microphone and also a soundboard." Currently, the virtual mic GUI only supports A4 tone streaming or listening to a real microphone. There is no way to play soundboard sounds through the virtual microphone.

**Required work:**
- Add `soundboard` dependency to `a4_virtual_mic_gui`
- Add soundboard controls to the GUI (play/stop buttons, sound selection)
- Route soundboard output into the virtual sink
- Show soundboard playback status

#### Gap 4: No Automatic Microphone Source Detection (Medium)

**Status:** Partially implemented. `microphone` crate can list input devices via cpal, but `a4_virtual_mic` uses `pactl list sources` for source names, and the GUI requires manual entry of source names.

**Why it matters:** Users must manually look up microphone source names with `pactl list sources short` and type them into the text field. This is not user-friendly.

**Required work:**
- Auto-discover microphone sources via pactl
- Populate a dropdown list in the GUI
- Auto-select default microphone

#### Gap 5: Windows Support Limitations (Medium)

**Status:** Virtual microphone creation is Unix-only (`pactl`/`module-null-sink`). Windows requires a signed virtual-audio-cable kernel driver.

**Why it matters:** The project cannot create a true virtual microphone on Windows without additional third-party drivers.

**Required work:**
- Document Windows limitations clearly
- Implement fallback modes for Windows (speaker mode only)
- Optionally integrate with VB-CABLE

#### Gap 6: No Docker/Container Setup (Medium)

**Status:** No Dockerfile or container configuration exists.

**Why it matters:** Makes deployment and testing harder, especially for CI/CD.

**Required work:**
- Create Dockerfile with all dependencies
- Document container usage

#### Gap 7: Incomplete Documentation (Medium)

**Status:** README files exist for some crates but are incomplete. No setup guide, troubleshooting guide, or usage examples exist in `docs/`.

**Required work:**
- Create comprehensive setup guide
- Create troubleshooting guide
- Create usage examples for all modes
- Document all public APIs

## Gap Severity Summary

| Severity | Count | Gaps |
|----------|-------|------|
| Critical | 3 | No browser accessibility, no amplitude wave, no soundboard integration |
| Medium | 4 | No auto device detection, Windows limitations, no Docker, incomplete docs |
| Low | 0 | — |

## Task List by Priority

### P0: Critical (Must have)

1. **Add amplitude wave visualization to `a4_virtual_mic_gui`**
   - Location: `rust/microphone/a4_virtual_mic/gui/src/main.rs`
   - Add real-time waveform drawing using egui painter
   - Sample levels from A4PaplayPlayer or MicPassthrough output

2. **Integrate soundboard into `a4_virtual_mic_gui`**
   - Add `soundboard` crate dependency to `a4_virtual_mic/gui/Cargo.toml`
   - Add soundboard controls (play/stop, sound selection)
   - Route soundboard output into virtual sink

3. **Create web accessibility path**
   - Evaluate WebAssembly build feasibility
   - Document how browser can access system virtual mic

### P1: Medium (Should have)

4. **Add automatic microphone source detection**
   - Parse `pactl list sources short` output in GUI
   - Populate dropdown instead of text field

5. **Create setup documentation**
   - `docs/virtual_mic/SETUP.MD` — step-by-step installation
   - `docs/virtual_mic/USAGE.MD` — how to use each mode
   - `docs/virtual_mic/TROUBLESHOOTING.MD` — common issues

6. **Add Docker support**
   - Dockerfile with pulseaudio-utils, libasound2-dev, etc.
   - Document container usage

### P2: Low (Nice to have)

7. **WebAssembly build target**
   - `wasm32-unknown-unknown` target
   - Web-based GUI

8. **Windows virtual audio cable support**
   - Document VB-CABLE integration
   - Windows-specific fallback modes

## Implementation Notes

- The `microphone` crate workspace includes `a4_virtual_mic` as a member, so they share the same `Cargo.lock` and can depend on each other via path dependencies.
- The `soundboard` crate is in a separate workspace (`rust/soundboard/`), so adding it as a dependency to `a4_virtual_mic_gui` requires either merging workspaces or adding it as an external dependency.
- All GUI code uses `eframe`/`egui` version 0.38.
- The virtual microphone path requires `pactl` and `paplay` from `pulseaudio-utils` package on Ubuntu.