# Raspberry Pi 3 Model B as a deploy target

Target hardware: **Raspberry Pi 3 Model B** — quad-core ARMv8
(Cortex-A53) @ 1.2 GHz, **1 GB RAM**, Wi-Fi / Bluetooth 4.1
(community SKU SC0022).

The relevant question for `godot/board_games` is not "can Godot run"
but "can it run *this* project": four 2D board games driven by Rust
GDExtensions, with Firebase auth and WebRTC online play.

## Verdict

**Blocked for GPU-accelerated and desktop-resolution Godot 4
deployment; conditionally plausible at low resolution.** Hardware
testing shows that the Pi 3's VideoCore IV GPU only exposes OpenGL ES
2.0 / OpenGL 2.1, while Godot 4's Compatibility renderer requires
OpenGL ES 3.0 / OpenGL 3.3. The GPU therefore cannot initialize any
Godot 4 renderer.

Software rendering is not automatically fatal because the games are
simple 2D card/board scenes. A real exported Spider build measured
about 3–6 FPS at 1280×800 but about 24–28 FPS after being resized to
480×320, at the cost of roughly 240–275% CPU and 287–300 MiB RSS. That
makes a low-resolution, turn-based Pi build worth evaluating, but not
yet something to promise: the measurement used a debug export and a
mostly static scene. See
[GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD).

The Pi 3 therefore has four possible paths: an experimental
low-resolution Godot 4 software-rendered build, a real port back to
**Godot 3's GLES2 backend**, a lightweight non-Godot renderer that
still targets GLES2 (see the macroquad section below), or a move to
Pi 4/5-class hardware. The remaining risks — **RAM** (1 GB shared
with the OS, compositor, and game), sustained CPU/thermals, and
**online play** (WebRTC + Firebase) — still need interactive
validation. See
[gles3_vs_gles2/](gles3_vs_gles2/) for the API-generation explanation.

## Godot 3 TriPeaks proof-of-concept

`godot/tripeaks_godot3/` now proves that the reusable Rust
`tripeaks_core` rules crate can run through Godot 3.6 GDNative on the
Pi 3. Its headless integration test loads the real scene, builds the
28-card tableau UI, exercises deterministic seeded deals, stock draw,
undo, legal moves, and duplicate-seed dealing, and exits cleanly.

The proof-of-concept needed two Pi-specific compatibility fixes:
`gdnative` must be built with its `custom-godot` feature against the
actual Godot 3.6 binary, and the archived `gdnative-core` crate needs
a small local patch for zero-argument calls whose argument pointer is
null under newer Rust compilers. The first native ARM64 build takes
roughly 9 minutes on the Pi 3; subsequent incremental builds are much
faster.

The project also uses Pi-sized textures: card SVGs import at 90×126
rather than their original 750×1050, and the table felt is reduced to
512×512. At 480×320 the scene renders correctly in an Xvfb smoke test.
With continuous rendering forced on for measurement, Xvfb/llvmpipe
produced mostly **21–23 FPS** while the Godot process used about
**221% CPU** and peaked around **304 MiB RSS**. That is close to the
Godot 4 software-rendered measurement, as expected: Xvfb cannot use
the Pi 3's GLES2 GPU, so it does not demonstrate the intended Godot 3
GPU advantage.

The normal project enables Godot 3's `run/low_processor_mode`, which
is appropriate for a static turn-based card scene. In the same Xvfb
setup, the mostly idle game process used about **9% CPU**; memory was
unchanged. The engine-reported FPS in that mode counts idle main-loop
iterations rather than continuous redraws, so it is not a rendering
benchmark. The remaining performance question must be answered on the
physical Pi display path, where Godot 3/GLES2 can use VideoCore IV.

## Godot 4 TriPeaks A/B counterpart

`godot/tripeaks_godot4/` is a scene-matched Godot 4.8 copy of the proof of
concept. It uses the production `rust/tripeaks/tripeaks_godot` GDExtension
rather than the Godot 3 GDNative shim, keeps the same 480×320 layout,
keyboard controls, 90×126 card rasterization scale, 512×512 felt, WAV
placement sounds, low-processor mode, and Pi performance-logging scripts.
Its headless integration test passes 50 checks under Godot 4.8.

The copy exists to make the engine decision measurable instead of
theoretical. Compare like for like with:

```sh
(cd godot/tripeaks_godot3 && ./run-with-health-checks.sh)
(cd godot/tripeaks_godot4 && ./run-with-health-checks.sh)
```

or use each project's `benchmark_xvfb.sh` for a controlled 480×320 Xvfb
run. Xvfb is only a CPU-rendering control: it cannot exercise VideoCore IV.
The decisive comparison is the physical display path, where the Godot 3
project can use GLES2 hardware acceleration while the Godot 4 project is
forced onto Mesa llvmpipe (`LIBGL_ALWAYS_SOFTWARE=1`). No Pi result for the
Godot 4 copy has been recorded yet; update
`GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD` before using it as evidence.

## Macroquad TriPeaks front-end (GLES2-native)

`rust/tripeaks/macroquad_app/` (`tripeaks-macroquad`) is a
[macroquad](https://github.com/not-fl3/macroquad) front-end over the
same `tripeaks_core` rules crate used by the ggez app and both Godot
ports. Its miniquad backend targets **OpenGL ES 2.0 / OpenGL 2.1** —
the newest GL the VideoCore IV exposes — so it is the only front-end
in this repo that can render on the Pi 3's GPU at all (ggez needs a
GL3-class context; Godot 4 needs GLES3).

The app keeps the ggez app's 900×660 virtual layout and letterboxes
it through a `Camera2D`, so it fits the 480×320-class panels on Pi
handheld builds as well as HDMI windows. Card faces are the shared
SVG art rasterized at 184×248 (2× card size ≈ 9 MiB of texture
memory); input is mouse or touch plus the same key bindings
(Space/D draw, U undo, N new, Esc/Q quit). Useful env vars:
`TRIPEAKS_SEED` (deterministic deal), `TRIPEAKS_WINDOW_SIZE=WxH`,
`TRIPEAKS_FULLSCREEN=1`, and `MACROQUAD_SCREENSHOT=path.png`
(writes the framebuffer and quits, for smoke tests).

Verified under Xvfb (llvmpipe): renders correctly at 900×660 and
letterboxed at 480×320. **Not yet run on physical Pi hardware** —
the open question is miniquad's windowing path on Raspberry Pi OS
(X11/GLX vs EGL on the console), which needs a hardware test.

## Why the project shape is light, but the renderer blocks it

- **Rendering method is the blocker.** `project.godot` uses
  `renderer/rendering_method="gl_compatibility"`, but in Godot 4 that
  requires OpenGL ES 3.x / OpenGL 3.3. The Pi 3's VideoCore IV supports
  only GLES2-generation APIs and has no Vulkan path. Godot 3 avoided
  this because it still had a real GLES2 backend; Godot 4 does not.
  See [gles3_vs_gles2/](gles3_vs_gles2/).
- **Games are 2D and lightweight.** Checkers, Klondike, Spider, and
  Chess are DOM-free 2D scenes with SVG card art; nothing here needs
  the Forward+/Mobile renderers or heavy 3D.
- **Rust cores are small.** `checkers_core`, `chess_core`,
  `klondike_core`, `spider_solitaire_core` are pure rules crates —
  negligible CPU and RAM. The heavy-ish part is `firebase_auth_godot`
  (token refresh + secure-store persistence) and `checkers_network`
  (WebRTC threads) in `checkers_godot`, still modest but worth
  measuring.
- **ARM CPU support is built into Godot 4.2+.** The project targets
  Godot 4.8 (`config/features=PackedStringArray("4.8")`), well past
  4.2, when official Linux export templates started shipping both
  `arm64` and `arm32` binaries. This solves CPU packaging only; it does
  not solve the Pi 3 GPU's missing GLES3/Vulkan support.

## Export / build path

These steps remain useful for measuring the software-rendered fallback or
moving to newer hardware; they do not make the Pi 3 GPU compatible with
Godot 4.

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
     weaker and not the primary target. Given the renderer blocker,
     do not assume adequacy without measuring a real scene.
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

- **RAM is tight after the renderer blocker.** 1 GB total. The
  software-rendered board-game measurement peaked around 287–300 MiB
  RSS for the game process before OS/compositor overhead. Avoid the
  editor on-device, close other apps, and test the full menu → game →
  rematch flow for OOMs.
- **Performance.** Cortex-A53 @ 1.2 GHz is slow by desktop
  standards, and with Godot 4 it also carries the full rasterization
  load through `llvmpipe`. The first real measurement found ~3–6 FPS
  at 1280×800 and ~24–28 FPS at 480×320, while consuming about
  240–275% CPU. Treat 480×320 as borderline and validate actual card
  dragging in a release build; do not assume a 30 FPS floor.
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

Renderer smoke-test results are recorded in
[GODOT4_GPU_INCOMPATIBILITY.MD](GODOT4_GPU_INCOMPATIBILITY.MD), and
initial real-game software-rendering numbers are recorded in
[GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD).
The remaining checks only matter if the low-resolution software-rendered
fallback is still being considered or if the project is ported to Godot
3/GLES2.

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

- [`gles3_vs_gles2/`](gles3_vs_gles2/) — why Godot 3/GLES2 can use
  the Pi 3 GPU but Godot 4 cannot
- [`GODOT4_GPU_INCOMPATIBILITY.MD`](GODOT4_GPU_INCOMPATIBILITY.MD) —
  measured hardware evidence and smoke-test results
- [`GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD`](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD) —
  real Spider/Klondike FPS, CPU, and memory measurements
- [`setup/README.MD`](setup/README.MD) — flashing the SD card and
  first boot (do this first)
- `godot/board_games/README.md` — project layout and per-game notes
- `godot/board_games/tools/build_gdextensions.sh` — extension build
  script to extend for Linux ARM targets
- `docs/technical/FIREBASE.MD` — auth/signalling backend details
- Godot docs: "Exporting for Linux" (architecture list, arm64/arm32)
