# Godot 4 software-rendering benchmark on the Pi 3

This note records the first real `godot/board_games` performance measurement
on the Raspberry Pi 3 Model B. It answers a narrower question than the GPU
compatibility notes: the Pi 3 GPU cannot run Godot 4, but perhaps the game's
simple 2D scenes are light enough for Mesa `llvmpipe` CPU rendering anyway.

The result is mixed:

| Configuration | Measured result | Interpretation |
|---|---:|---|
| Spider at 1280×800 | about **3–6 FPS** | Not usable |
| Spider resized to 480×320 | about **24–28 FPS** | Borderline but plausible for turn-based cards |
| Klondike direct scene at 480×320 | about **25 FPS** | Consistent supporting measurement |
| Exported process memory | about **287–300 MiB RSS** | Fits in 1 GB, but leaves limited headroom |
| Exported process CPU at 480×320 | about **240–275%** | Roughly 2.4–2.75 of the 4 Cortex-A53 cores |

The most important conclusion is that **software rendering is resolution
limited in practice**. The same scene changes from unusable to potentially
playable when the output is reduced from 1280×800 to 480×320.

## Why simple 2D is not free

Source inspection found no advanced rendering features in
`godot/board_games`:

- no custom shader materials
- no particles
- no 2D/3D lights
- no HDR, bloom, glow, or post-processing setup
- no 3D nodes
- no `SubViewport`-based compositing
- mostly `Control`, `TextureRect`, labels, buttons, simple PNG/SVG textures,
  and small `_draw()` routines

That means the project does not need GLES3-specific visual features. However,
it does not mean rendering is free. Even a plain card image or text glyph is
still drawn through Godot's Compatibility renderer. On the Pi 3 that renderer
cannot use the GPU, so every pixel, texture sample, blend, glyph, and UI
element is produced by the CPU instead.

In other words:

- **Advanced GPU features are not required.** Correct.
- **Some rasterizer is still required.** Also correct.
- On this hardware, that rasterizer is Mesa `llvmpipe` running on the same
  CPU cores needed by the game, OS, audio, networking, Firebase, and WebRTC.

## Benchmark setup

The primary measurement used the published `v1.0.11`
`BoardGamesLinuxARM64.zip` artifact. Note that the CI export is currently a
**debug** Godot export with debug Rust libraries, so these numbers are not a
best-case release-build measurement.

Environment:

- Raspberry Pi 3 Model B
- aarch64 Debian trixie
- Mesa 26.2.8
- `LIBGL_ALWAYS_SOFTWARE=1`
- Godot 4.8 compatibility renderer through Mesa `llvmpipe`
- Xvfb at 1280×800
- audio driver disabled for the benchmark
- `--print-fps` used for per-second FPS reporting

The normal game-select scene was launched first. Automated input opened the
Spider game. After measuring at the default size, the window was resized to
480×320 to model a future low-resolution/Game HAT build.

This is not a perfect production measurement:

- Xvfb is not the same display path as Cage/Wayland or the physical HDMI
  output.
- The artifact is a debug export, not a release export.
- The scene was mostly static; card dragging and network play still need
  interactive measurements.
- The CPU percentages below are process CPU utilization where 100% means one
  fully used core. The Pi 3 has 400% total theoretical CPU capacity across
  four cores.

## 1280×800 result

After Spider loaded at the menu-driven 1280×800 size, the FPS settled mostly
in the low single digits:

```text
Project FPS: 3–6, commonly about 5
```

This is not usable for interactive play. It is also a warning against
assuming that "2D card game" automatically means "cheap enough for software
rendering." At desktop-like resolutions, llvmpipe cannot rasterize the scene
fast enough on the Pi 3.

The current game-select code explicitly requests this size:

```gdscript
DisplayServer.window_set_size(Vector2i(1280, 800))
```

So a stock build will enter the unsuitable configuration even when attached
to a smaller display unless a Pi-specific low-resolution path is added.

## 480×320 result

After resizing the same running Spider scene to 480×320, the stable FPS
samples were generally:

```text
Project FPS: 24–28
```

A separate supporting measurement launched the Klondike scene directly
through the Godot runtime with the exported PCK and the GLES renderer variant.
It produced approximately:

```text
Project FPS: 25–26
```

For turn-based card and board games, 24–28 FPS is potentially acceptable.
It is not smooth desktop-class performance, but card selection and dragging
do not inherently require 60 FPS. Input latency and drag smoothness still
need hands-on verification.

The 480×320 result represents a hypothetical low-resolution build. It does
not mean the current unmodified export will perform this way, because the
menu currently forces 1280×800.

## Memory and CPU cost

The exported process peaked at approximately:

```text
307,512 KiB RSS at 1280×800
293,612 KiB RSS after resizing to 480×320
```

That is about 287–300 MiB. Memory alone does not rule the Pi 3 out, although
it is significant on a 1 GB device once the OS, compositor, audio stack,
browser-like Firebase/WebRTC dependencies, and other processes are included.

CPU use remained high even after resizing:

```text
approximately 240–275% CPU
```

That is roughly 2.4–2.75 Cortex-A53 cores, or 60–69% of the Pi 3's total
four-core CPU capacity, used largely for rasterization. This has several
consequences:

- less headroom for Firebase, WebRTC, audio, and OS work
- higher power draw on a battery-powered Game HAT build
- greater thermal/throttling risk during sustained play
- little margin for more complex scenes or effects

## Decision guidance

Do **not** treat the Pi 3 GPU incompatibility as an automatic reason to
port back to Godot 3. The game is visually simple enough that software
rendering is worth testing at low resolution.

At the same time, do not treat the lack of advanced rendering features as
proof that Pi 3 performance is solved. The measurements show a hard
resolution/CPU tradeoff:

- **480×320:** plausible enough to prototype and evaluate interactively
- **1280×800:** not viable in the measured configuration
- **60 FPS:** unlikely
- **low power / cool sustained operation:** questionable because CPU use is
  high even when the scene is visually simple

Porting to Godot 3/GLES2 is still the only way to use the Pi 3's actual GPU.
That could reduce CPU use and improve performance substantially, but it is a
real port because this project uses Godot 4 GDExtensions and `godot-rust`;
Godot 3 uses the older GDNative interface. A Pi 4/5 remains the lower-risk
hardware path for Godot 4.

## Next measurements needed

Before deciding between software-rendered Godot 4, a Godot 3 port, or newer
hardware:

1. Run `godot/tripeaks_godot3/` on the physical display path and compare
   FPS, CPU, RSS, temperature, frequency, and throttling logs. (Both
   `tripeaks_godot3` and the Godot 4 A/B project were later removed —
   the TriPeaks code merged into `godot/board_games_godot3/rust`. The
   scene-matched Godot 4 A/B project `godot/tripeaks_godot4/` was removed;
   its test case and setup notes are preserved in
   [gles3_vs_gles2/TRIPEAKS_GODOT4_TEST_CASE.MD](gles3_vs_gles2/TRIPEAKS_GODOT4_TEST_CASE.MD).)
2. Build a release-profile ARM64 export rather than using the current debug
   artifact.
3. Add a real low-resolution Pi/handheld mode instead of forcing 1280×800.
4. Measure actual card dragging and menu interaction at 480×320.
5. Measure on the real HDMI/Wayland path, not only Xvfb.
6. Record temperature, throttling, memory, and CPU during a full game.
7. Test online play only after local interactive play is acceptable.
8. Investigate texture-size reduction for the SVG card assets if CPU or
   memory remains a bottleneck.

## Related

- [`gles3_vs_gles2/`](gles3_vs_gles2/) — why the Pi 3 GPU works only with
  Godot 3's GLES2 generation, not any Godot 4 renderer
- [`GODOT4_GPU_INCOMPATIBILITY.MD`](GODOT4_GPU_INCOMPATIBILITY.MD) — the
  hardware/API incompatibility evidence and smoke-test results
- [`RASPBERRY_PI_3.MD`](RASPBERRY_PI_3.MD) — overall Pi 3 deploy-target
  assessment
