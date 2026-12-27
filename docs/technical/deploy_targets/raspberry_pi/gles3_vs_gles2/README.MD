# GLES3 vs GLES2 on the Raspberry Pi 3

## Short answer

The Pi 3's **VideoCore IV** GPU supports the graphics API generation used by
**Godot 3's GLES2 backend**, but not the API generation required by **any**
Godot 4 renderer:

| Engine / renderer | Graphics API needed | GPU API compatible? |
|---|---|---|
| **Godot 3 — GLES2 backend** | OpenGL ES 2.0 (mobile) / OpenGL 2.1 (desktop) | **Yes** — this is exactly what VideoCore IV provides |
| **Godot 3 — GLES3 backend** | OpenGL ES 3.0 / OpenGL 3.3 | **No** — the Pi 3 GPU does not provide GLES3 |
| **Godot 4 — Forward+** | Vulkan 1.0 / Direct3D 12 / Metal | **No** — VideoCore IV has no Vulkan driver |
| **Godot 4 — Mobile** | Vulkan 1.0 / Direct3D 12 / Metal | **No** — same reason |
| **Godot 4 — Compatibility (`gl_compatibility`)** | OpenGL ES 3.0 (mobile) / OpenGL 3.3 (desktop) / WebGL 2.0 | **No** — "compatibility" means low-end GLES3-era hardware, **not** GLES2 hardware |

So "it works in Godot 3 but not Godot 4" is not a performance regression —
it is an **API coverage** difference:

- Godot 3 ships **two** OpenGL rasterizers and keeps a genuine GLES2 code
  path for exactly this class of hardware.
- Godot 4 removed that path. Its least-demanding renderer, Compatibility,
  is still built on the GLES3 / OpenGL 3.3 / WebGL 2.0 contract.
- The Pi 3's VideoCore IV tops out at OpenGL ES 2.0 / OpenGL 2.1 and has
  no Vulkan support, so there is no Godot 4 renderer that can use the GPU.

## Why the Pi 3 is stuck at GLES2

This is a hardware-generation limit, not a missing setting. Raspberry Pi's
own driver update states it directly: the Pi 4's VideoCore VI is capable of
OpenGL ES 3.2, while the Pi 3's VideoCore IV "could only do OpenGL ES 2.0."
Mesa's VC4 documentation says the same thing — the VC4 driver is a nearly
conformant **GLES2** driver and exposes OpenGL 2.1 on the desktop side.

The renderer string seen on the device can be confusing:

```text
GL renderer: VC4 V3D 2.1
```

`V3D 2.1` is the version of the 3D hardware block inside VideoCore IV. It
is **not** an OpenGL ES version number and does not imply any GLES3 support.

## Measured on this repository's Pi 3B

Direct EGL testing on the target device (aarch64 Debian trixie, Mesa
26.2.8) matches the published limits exactly:

```text
OpenGL ES 2.0 context: ok — GL_VERSION=OpenGL ES 2.0 Mesa 26.2.8
                       GL_RENDERER=VC4 V3D 2.1
OpenGL ES 3.x context: FAILED — eglCreateContext error 0x3005 / 12293
```

A minimal Godot 4.8 export ([`godot/pi_hardware_smoke/`](../../../../../godot/pi_hardware_smoke/)) therefore fails to
initialize the Compatibility renderer against the hardware driver:

```text
EGL driver name: vc4
GL renderer: VC4 V3D 2.1
ERROR: Can't create an EGL context. Error code: 12293
ERROR: Could not initialize OpenGL ES.
```

The same export **does** reach its scene when Mesa is forced into CPU
rendering (`LIBGL_ALWAYS_SOFTWARE=1`), because `llvmpipe` implements GLES3
in software on the Cortex-A53 cores:

```text
OpenGL API OpenGL ES 3.2 Mesa 26.2.8 — Compatibility — Using Device: Mesa — llvmpipe
pi-smoke: scene ready
pi-smoke: display=Wayland
pi-smoke: rendering_driver=opengl3_es
pi-smoke: video_adapter=llvmpipe (LLVM 19.1.7, 128 bits)
```

That is proof the exported ARM64 binary is correct, **not** proof that the
Pi 3 GPU can run Godot 4. The CPU is doing all rasterization on a 1 GB,
1.2 GHz quad-core device. Initial real-game FPS/CPU/RAM measurements are in
[`../GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD`](../GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD),
and the scene-matched Godot 3 vs Godot 4 comparison that decided the
engine choice for the board-game build is in
[`../GODOT3_VS_GODOT4_TRIPEAKS_BENCHMARK.MD`](../GODOT3_VS_GODOT4_TRIPEAKS_BENCHMARK.MD).

## What "Godot 3 supports it" really means

Godot 3's documentation defines two OpenGL backends:

- **GLES2 backend** → OpenGL ES 2.0 / OpenGL 2.1 / WebGL 1.0
- **GLES3 backend** → OpenGL ES 3.0 / OpenGL 3.3 / WebGL 2.0

Only the first one intersects with VideoCore IV. A Godot 3 project still
has to select the GLES2 driver explicitly — simply using Godot 3 with its
GLES3 backend would hit the same wall. Separately, the game or engine still
needs an ARM Linux build; graphics API compatibility does not by itself
solve packaging.

For simple 2D board/card games the GLES2 backend is a reasonable fit, but
it is a real downgrade with documented limitations: no GPU particles, no
HDR, fewer shader built-ins, no GIProbe, more CPU fallbacks, and worse
scaling with lights. None of those matter much for flat 2D card scenes,
which is why the Pi 3 was plausible in the first place.

Important for this repository: moving `godot/board_games` back to Godot 3
is **not** a configuration toggle. The project is built on Godot 4
GDExtensions (`godot-rust`); Godot 3 uses the older GDNative API, so the
Rust bindings and scene scripts would need a real port.

## Practical guidance

- **Need reliable Godot 4 performance?** Use a Pi 4 / Pi 5 or another
  board with OpenGL ES 3.x or Vulkan. The Pi 3 is below the API floor of
  every Godot 4 renderer.
- **Need Pi 3 specifically?** Target **Godot 3 with the GLES2 backend**
  and treat it as a port, not a re-export.
- **Want to evaluate Pi 3 without porting first?** A low-resolution,
  software-rendered Godot 4 build is experimentally plausible for simple
  turn-based 2D games, but measured CPU cost is high; see
  [`../GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD`](../GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD).
- **Need only a smoke test?** `godot/pi_hardware_smoke/` plus
  `LIBGL_ALWAYS_SOFTWARE=1` proves the ARM64 export and the display
  pipeline, but the benchmark document is the gameplay-relevant measurement.

## References

- Godot 3.6 — *Differences between GLES2 and GLES3* (backend → API mapping
  and the GLES2 feature limitations):
  <https://docs.godotengine.org/en/3.6/tutorials/rendering/gles2_gles3_differences.html>
- Godot 4.8 — *Overview of renderers* (Forward+/Mobile/Compatibility and
  their rendering drivers):
  <https://docs.godotengine.org/en/4.8/tutorials/rendering/renderers.html>
- Godot — *System requirements* (Compatibility renderer requires full
  OpenGL 3.3 / OpenGL ES 3.0):
  <https://docs.godotengine.org/en/stable/about/system_requirements.html>
- Raspberry Pi — *VC4 and V3D OpenGL drivers: an update* (VideoCore IV is
  GLES2-only, VideoCore VI reaches GLES3.2):
  <https://www.raspberrypi.com/news/vc4-and-v3d-opengl-drivers-for-raspberry-pi-an-update/>
- Mesa — *VC4 driver documentation*:
  <https://docs.mesa3d.org/drivers/vc4.html>

Related notes in this repository: [`../GODOT4_GPU_INCOMPATIBILITY.MD`](../GODOT4_GPU_INCOMPATIBILITY.MD)
and the smoke-test project at [`godot/pi_hardware_smoke/`](../../../../../godot/pi_hardware_smoke/).
