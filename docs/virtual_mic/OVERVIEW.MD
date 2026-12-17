# Virtual Microphone Project Overview

This document outlines the current state of the virtual microphone project, identifies gaps, and lists tasks needed to make it ready for use in Google Meetings and other browser-based applications.

## Project Goal

Create a virtual microphone input available for Google Meetings in a browser, written entirely in Rust. It should:

- Display a GUI showing a simple amplitude wave of audio currently sent as output
- Allow input from another microphone
- Include a soundboard for playing pre-recorded sounds
- Run on Ubuntu/Linux (PulseAudio/PipeWire) with fallback options

## Architecture

The project is structured as a Rust Cargo workspace under `rust/microphone/`:

| Crate | Path | Purpose |
|-------|------|---------|
| `microphone` | `rust/microphone/` | Core library for microphone enumeration and audio capture |
| `a4_virtual_mic` | `rust/microphone/a4_virtual_mic/` | Virtual microphone creation (PulseAudio/PipeWire) |
| `a4_virtual_mic/gui` | `rust/microphone/a4_virtual_mic/gui/` | egui GUI for controlling virtual microphone |
| `microphone/ui` | `rust/microphone/ui/` | Terminal UI for microphone monitoring |
| `microphone/gui` | `rust/microphone/gui/` | egui GUI for microphone monitoring |
| `soundboard` | `rust/soundboard/` | Sound library for playing synthesized melodies |

## Current State: What's Already Built

### 1. Core Microphone Library (`microphone` crate)

**Location:** `rust/microphone/src/lib.rs`

Features implemented:
- ✅ Input device enumeration (`list_input_devices`)
- ✅ Default device detection (`default_input_device`)
- ✅ Audio capture (`MicrophoneCapture::start` / `MicrophoneCapture::start_from_id`)
- ✅ Level/RMS detection (`LevelDetector`)
- ✅ Terminal UI (`microphone_ui`)
- ✅ egui GUI (`microphone_gui`)

### 2. Virtual Microphone (`a4_virtual_mic` crate)

**Location:** `rust/microphone/a4_virtual_mic/src/lib.rs`

Features implemented:
- ✅ Virtual sink creation (`module-null-sink` via `pactl`)
- ✅ Virtual source creation (`module-remap-source` via `pactl`)
- ✅ A4 (440 Hz) tone generation (`ToneGenerator`)
- ✅ Constant tone streaming into virtual sink (`A4PaplayPlayer`)
- ✅ Real microphone passthrough via `module-loopback` (`MicPassthrough`)
- ✅ Speaker fallback playback (`A4Speaker` via cpal)
- ✅ WAV export (`a4_wav_bytes`)
- ✅ Status check (`--check` mode)
- ✅ CLI demo binary
- ✅ egui GUI (`a4_virtual_mic_gui`)

### 3. Virtual Microphone GUI (`a4_virtual_mic_gui` crate)

**Location:** `rust/microphone/a4_virtual_mic/gui/src/main.rs`

Features implemented:
- ✅ Create/unload virtual microphone
- ✅ Start/stop A4 tone streaming
- ✅ Listen in on a real microphone (passthrough)
- ✅ Play to speakers (fallback)
- ✅ Amplitude slider (0.0–1.0)
- ✅ Microphone source selection text field
- ✅ System status display (pactl, paplay, server, virtual source presence)
- ✅ Event log
- ✅ Status check mode (`--check`)
- ✅ Unit tests

### 4. Soundboard (`soundboard` crate)

**Location:** `rust/soundboard/src/lib.rs`

Features implemented:
- ✅ Melody synthesis (`synthesize_melody`)
- ✅ Note sheet parsing (`parse_note_sheet`)
- ✅ WAV byte generation (`synthesize_melody_with_settings`)
- ✅ WAV playback via rodio (`Soundboard::play_wav`)
- ✅ Built-in tunes: Twinkle Twinkle Little Star, All Star opening, Mary Had a Little Lamb, Ode to Joy, Freak on a Leash, Funkytown, You Win jingle
- ✅ Soft rendering for quieter jingles (`synthesize_melody_soft`)
- ✅ Unit tests for all tunes

### 5. Terminal Microphone UI (`microphone_ui` crate)

**Location:** `rust/microphone/ui/src/main.rs`

Features implemented:
- ✅ Interactive terminal UI
- ✅ Device listing and selection
- ✅ Live peak/RMS meter
- ✅ Speech vs. quiet indicator
- ✅ Search/filter devices
- ✅ Status check mode (`--check`)
- ✅ Unit tests

### 6. egui Microphone GUI (`microphone_gui` crate)

**Location:** `rust/microphone/gui/src/main.rs`

Features implemented:
- ✅ egui windowed GUI
- ✅ Device enumeration and default detection
- ✅ Live level history graph
- ✅ Speech threshold control
- ✅ Speaker playback monitoring
- ✅ Unit tests

## Gaps: What's Missing

### Critical Gaps

| # | Gap | Impact |
|---|-----|--------|
| 1 | **No browser accessibility** | Cannot be used directly in Google Meetings without additional tooling |
| 2 | **No amplitude wave visualization** | GUI lacks real-time waveform display of output audio |
| 3 | **No soundboard integration in virtual mic GUI** | Cannot play sounds through the virtual mic interface |
| 4 | **No WebAssembly build target** | Cannot run in browser |
| 5 | **No HTTP server or remote API** | Cannot be controlled remotely |

### Medium Gaps

| # | Gap | Impact |
|---|-----|--------|
| 6 | **Windows virtual mic requires signed driver** | True virtual mic not possible on Windows without VB-CABLE |
| 7 | **No automatic sound device detection** | Users must manually specify microphone source names |
| 8 | **Requires `pactl`/`paplay` tools** | Not available on minimal installations |
| 9 | **No Docker/container setup** | Harder to deploy consistently |

### Documentation Gaps

| # | Gap | Impact |
|---|-----|--------|
| 10 | **No setup guide** | New users must read source code to understand setup |
| 11 | **No troubleshooting guide** | Debugging failed setups is difficult |
| 12 | **No example configuration** | Users don't know recommended settings |

## Tasks Required to Complete the Project

### Phase 1: Documentation & Setup (1-2 weeks)

1. **Create comprehensive documentation** (this file)
   - Document all existing features with examples
   - Document installation steps for all platforms
   - Document configuration options

2. **Create README files for each crate**
   - `rust/microphone/a4_virtual_mic/README.MD` (partially exists)
   - `rust/microphone/a4_virtual_mic/gui/README.MD`
   - `rust/soundboard/README.MD` (partially exists)

3. **Add example scripts**
   - Example showing virtual mic setup
   - Example showing soundboard integration
   - Example showing passthrough mode

### Phase 2: GUI Enhancements (2-4 weeks)

4. **Add amplitude wave visualization to `a4_virtual_mic_gui`**
   - Implement real-time waveform display using egui
   - Show amplitude of audio sent to virtual sink
   - Add time-based history graph
   - Include amplitude scale indicator

5. **Integrate soundboard into virtual mic GUI**
   - Add soundboard controls to `a4_virtual_mic_gui`
   - Allow playing soundboard sounds through virtual mic
   - Show soundboard playback status

6. **Improve status display**
   - Show current mode (A4 tone vs. microphone passthrough)
   - Show sound server connection status
   - Show microphone input level

7. **Add automatic device detection**
   - Auto-discover available microphones via pactl
   - Populate microphone source dropdown automatically

### Phase 3: Browser/Remote Access (1-2 months)

8. **Create WebAssembly build target**
   - Build core library for wasm32-unknown-unknown
   - Create web-based GUI using egui or similar
   - Package for browser deployment

9. **Add HTTP server or remote API**
   - Simple HTTP server for controlling virtual mic
   - REST API endpoints for start/stop/mode switching
   - WebSocket for real-time audio visualization

10. **Browser accessibility**
    - Make virtual mic selectable as input in Google Meetings
    - Test with Chrome/Firefox/Edge

### Phase 4: Windows Support (ongoing)

11. **Implement Windows virtual audio cable support**
    - Use VB-CABLE or similar virtual audio driver
    - Implement passthrough mode differently for Windows
    - Test on Windows platforms

### Phase 5: Testing & Quality Assurance (ongoing)

12. **Add comprehensive test suite**
    - GUI interaction tests
    - Sound server connectivity tests
    - Cross-platform compatibility tests

13. **Create CI pipeline**
    - Automated builds on push
    - Test runner for all crates
    - Release artifact generation

## Recommended Implementation Order

1. Start with Phase 1 (documentation) — no code changes needed, just documentation
2. Move to Phase 2 (GUI enhancements) — add amplitude wave and soundboard integration
3. Phase 3 (browser access) — most complex, requires WebAssembly
4. Phase 4 (Windows support) — optional, depends on target platforms
5. Phase 5 (testing) — continuous throughout

## Success Criteria

The project is ready for use when:
- ✅ Virtual microphone can be created and destroyed easily
- ✅ GUI shows real-time amplitude wave of output
- ✅ Users can select another microphone as input source
- ✅ Soundboard sounds can be played through the virtual mic
- ✅ All features are documented with examples
- ✅ Build works on Ubuntu/Linux with PulseAudio/PipeWire