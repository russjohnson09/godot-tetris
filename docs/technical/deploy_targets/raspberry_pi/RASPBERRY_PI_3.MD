# Raspberry Pi 3 Model B as a deploy target

Target hardware: **Raspberry Pi 3 Model B** — quad-core ARMv8
(Cortex-A53) @ 1.2 GHz, **1 GB RAM**, Wi-Fi / Bluetooth 4.1
(community SKU SC0022).

The relevant question for `godot/board_games` is not "can Godot run"
but "can it run *this* project": four 2D board games driven by Rust
GDExtensions, with Firebase auth and WebRTC online play.

## Verdict

**Feasible for local play.** A 2D `gl_compatibility` build should run
at a usable framerate on the Pi 3, and the Rust game-logic crates are
tiny relative to the budget. The main risks are **RAM** (1 GB shared
with the OS, X/Wayland, and the game) and **online play** (WebRTC +
Firebase on a 1 GB device, plus whether audio works under the Pi's
audio stack). Treat networked play as the thing to verify first on
real hardware before promising it.

## Why this project is a good fit

- **Rendering method already matches.** `project.godot` uses
  `renderer/rendering_method="gl_compatibility"`, which maps to
  OpenGL ES 3.x — the only GPU API the Pi 3's VideoCore IV supports.
  No Vulkan path exists on this hardware, and none is needed.
- **Games are 2D and lightweight.** Checkers, Klondike, Spider, and
  Chess are DOM-free 2D scenes with SVG card art; nothing here needs
  the Forward+/Mobile renderers or heavy 3D.
- **Rust cores are small.** `checkers_core`, `chess_core`,
  `klondike_core`, `spider_solitaire_core` are pure rules crates —
  negligible CPU and RAM. The heavy-ish part is `firebase_auth_godot`
  (token refresh + secure-store persistence) and `checkers_network`
  (WebRTC threads) in `checkers_godot`, still modest but worth
  measuring.
- **ARM support is built into Godot 4.2+.** The project targets
  Godot 4.8 (`config/features=PackedStringArray("4.8")`), well past
  4.2, when official Linux export templates started shipping both
  `arm64` and `arm32` binaries (see the Godot docs, "Exporting for
  Linux", and Calinou's note in godotengine/godot-proposals#988).

## Export / build path

1. **Export template.** Use a stock Godot 4.8 export-template set —
   no custom template build needed. In the Linux/X11 export preset,
   set the architecture dropdown to **`arm64`** or **`arm32`**
   (default is `x86_64`). Download the matching templates via
   *Project → Manage Export Templates* on a dev machine.

2. **Architecture choice depends on the Pi OS:**
   - **`arm64`** — requires a 64-bit ARM OS. Raspberry Pi OS
     (formerly Raspbian) only became 64-bit by default in late
     2023; older installs and most tutorials still ship 32-bit.
     Ubuntu Server/Desktop 23.10+ and other Debian arm64 distros
     work fine.
   - **`arm32`** — the safe choice for stock Raspberry Pi OS
     regardless of age. Godot's docs note ARM32 performance is
     weaker and not the primary target, but for this 2D project it
     should be adequate; measure before committing.
   - Rule of thumb: pick `arm64` only after confirming
     `uname -m` prints `aarch64` on the target.

3. **GDExtensions.** The `.gdextension` files already declare Linux
   arm64 cdylib paths, and `export_presets.cfg` includes a
   **Linux ARM64** preset. GitHub Actions builds that preset on the
   native `ubuntu-24.04-arm` runner and publishes
   `BoardGamesLinuxARM64.zip`, so a Pi 3 does not need to compile the
   Rust crates locally. For an on-device build,
   `scripts/pi/build_board_games.sh` builds the crates natively and
   exports the same preset.

4. **Run environment.** Needs an X11 or Wayland session plus audio:
   - Raspberry Pi OS with desktop, or a lighter distro; run the
     export with `DISPLAY` set.
   - Audio: Pi 3 audio goes through ALSA/PulseAudio to HDMI or the
     3.5 mm jack (no dedicated DAC; quality is mediocre). The
     generated Kenney card-drop WAVs in `assets/` will work, but
     verify `AudioServer.get_output_latency()` doesn't break
     gameplay-feel assumptions.

## Handheld options: GamePi43 or Game HAT

The closest PSP-like accessory for a self-contained console build is
the **Waveshare GamePi43 Accessories Kit** (~$60 at Waveshare; Pi,
SD card, and two 18650 batteries sold separately). It is officially
compatible with the Pi 3B and provides:

- 4.3" IPS display, 800×480, connected over HDMI
- Onboard speaker + earphone jack fed from the HDMI display path
- GPIO controls: d-pad, A/B/X/Y, Start/Select, hotkey, and two
  shoulder buttons
- Charge circuit and battery-level indicator for two 18650 cells
- Acrylic handheld case

Its main omission is a true analog stick: all controls are digital.
The smaller **Waveshare Game HAT** (~$45 at PiShop.us, SKU 2149) is
the cheaper alternative, with a 3.5" 480×320 HDMI display, one 18650
cell, and a thumbstick-shaped control — but that control is also
digital rather than analog. Detailed comparison and purchasing notes:
[gamepi43/](gamepi43/) and [game_hat/](game_hat/).

The buttons land on the Pi's 40-pin GPIO header (J8). Useful
references: the [official GPIO pinout
diagram](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html#gpio),
the [Waveshare GamePi43 wiki](https://www.waveshare.com/wiki/GamePi43),
and the [Waveshare Game HAT wiki](https://www.waveshare.com/wiki/Game_HAT)
for key mappings.

Implications for `godot/board_games`:

- **Input needs a driver or bridge.** GPIO buttons are invisible to
  Godot until something exposes them as a Linux gamepad or translates
  them into `InputEventJoypadButton`/`InputEventKey` events. RetroPie
  uses `mk_arcade_joystick`; reusing that approach may be simpler than
  writing a custom userspace bridge.
- **800×480 is usable but still below the project's 1280×800
  viewport.** With `canvas_items`/`expand` stretch, GamePi43 scales
  to roughly 60–62.5% linearly. That is much better than the Game
  HAT's 480×320 (~37.5–40%), but cards and text still need a handheld
  UI pass.
- **Console-style input only** (no touchscreen). Fine for
  checkers/chess/spider; Klondike's drag-and-drop needs either a
  cursor mapping or a dpad-driven card selection scheme.
- Neither accessory changes the RAM/perf picture — they are
  form-factor accessories, not performance upgrades.
- **No heatsink included**, and the acrylic case restricts airflow.
  Add low-profile stick-on heatsinks (~$5) — see
  [heatsinks/](heatsinks/) for which chips to cool and how to verify
  temps.

Sequencing: verify the plain export on a monitor + keyboard first,
then take on the handheld input driver and UI scaling.

## Constraints and risks

- **RAM is the hard limit.** 1 GB total. Godot 4's baseline cost is
  higher than Godot 3's (per Calinou, upstream expects "Pi 4 or
  similar"). Mitigations: `gl_compatibility` (already set), keep
  textures uncompressed-at-runtime where possible, avoid the editor
  on-device (editor alone can exhaust the Pi), close other apps.
  Expect occasional OOM on the heaviest scene (game-select + all
  loaded cards); test the full menu → game → rematch flow.
- **Performance.** Cortex-A53 @ 1.2 GHz is slow by desktop
  standards. 2D card/board scenes should hold 60 fps for gameplay,
  but don't promise it for menus with many animated elements. A
  target of 30 fps is the realistic floor to aim for.
- **Thermals/power.** Undervolted or poorly powered Pi 3s
  throttle; use a good 5 V/2.5 A supply. Not a software issue but
  will be blamed on the port if ignored.
- **Firebase + WebRTC.** `checkers_network` runs WebRTC threads and
  Firestore signalling; on 1 GB this adds resident memory and CPU.
  Also, the secure-store token persistence (`firebase_auth_godot`)
  may not have a Linux implementation — check what backend it uses
  on Linux before assuming sign-in works.
- **32-bit caveats.** If forced to `arm32`, address space is
  ~3 GB — fine for this project, but it rules out any future
  memory-heavy feature.

## What to verify on hardware

- [ ] `uname -m` on the target; choose `arm64` vs `arm32` export
- [ ] Both GDExtension `.so`s built for the right triple and loaded
      (no "GDExtension library not found" in the log)
- [ ] Each of the four games reaches a playable state at acceptable
      fps; record fps in `tools/`-style headless/manual check
- [ ] Sign-in / anonymous auth works on Linux (secure-store backend
      exists?)
- [ ] Host + join a WebRTC game between the Pi and a desktop client;
      watch RAM (`/proc/meminfo`, `top`) during play
- [ ] Audio output path chosen (HDMI vs jack) and latency acceptable
- [ ] Rematch flow doesn't leak connections or grow memory

## Related

- [`setup/README.MD`](setup/README.MD) — flashing the SD card and
  first boot (do this first)
- `godot/board_games/README.md` — project layout and per-game notes
- `godot/board_games/tools/build_gdextensions.sh` — extension build
  script to extend for Linux ARM targets
- `docs/technical/FIREBASE.MD` — auth/signalling backend details
- Godot docs: "Exporting for Linux" (architecture list, arm64/arm32)
