# Pi 3 GPU incompatibility with Godot 4

**Status: confirmed hardware incompatibility.** The Raspberry Pi 3 Model B's
VideoCore IV GPU cannot create the OpenGL/OpenGL ES context required by this
project's Godot 4 `gl_compatibility` renderer. A minimal exported ARM64
project fails against the hardware driver and only reaches its scene when
Mesa's CPU software rasterizer is forced.

For the broader API-generation explanation, see
[gles3_vs_gles2/](gles3_vs_gles2/).

## Result summary

| Configuration | Result |
|---|---|
| Native VideoCore IV / VC4 driver | **Fails** — no OpenGL 3.3 or OpenGL ES 3.0 context |
| Mesa `llvmpipe` software rendering | **Starts** — GLES 3.2 is emulated on the Cortex-A53 CPU |
| GPU-accelerated Godot 4 on Pi 3 | **Not possible** with current hardware/driver/API support |
| Usable gameplay performance | **Partially measured** — unusable at 1280×800, borderline at 480×320; interactive/release performance still unproven |

## Graphics API facts

Godot 4's Compatibility renderer requires one of:

- desktop **OpenGL 3.3**, or
- mobile **OpenGL ES 3.0**

Forward+ and Mobile require Vulkan, Direct3D 12, or Metal instead. The Pi 3
has no usable Vulkan support.

The Pi 3 Model B's VideoCore IV hardware/driver exposes only older APIs:

- desktop OpenGL: approximately **OpenGL 2.1**
- OpenGL ES: **OpenGL ES 2.0**

This is not the same thing as the `VC4 V3D 2.1` renderer string. `V3D 2.1` is
the VideoCore 3D hardware block version; it does **not** mean OpenGL ES 2.1
or any OpenGL ES 3.x support.

## Measured on the target Pi 3

These results were produced on the actual Raspberry Pi 3 Model B target with
aarch64 Debian trixie, Mesa 26.2.8, and the VC4 driver:

```text
--- hardware driver ---
GL 2.1 context: GL_VERSION=2.1 Mesa 26.2.8-1~bpo13+0~rpt1
                GL_RENDERER=VC4 V3D 2.1
GL 3.3 context: FAILED

OpenGL ES 2.0 context: GL_VERSION=OpenGL ES 2.0 Mesa 26.2.8-1~bpo13+0~rpt1
                       GL_RENDERER=VC4 V3D 2.1
OpenGL ES 3.x context: FAILED
```

For comparison, forcing Mesa's software rasterizer exposes modern API levels,
but they are implemented on the CPU rather than by the VideoCore IV GPU:

```text
--- llvmpipe software rendering ---
GL context:      GL_VERSION=4.6 Mesa 26.2.8-1~bpo13+0~rpt1
                 GL_RENDERER=llvmpipe
OpenGL ES context: GL_VERSION=OpenGL ES 3.2 Mesa 26.2.8-1~bpo13+0~rpt1
                 GL_RENDERER=llvmpipe
```

## Exported Godot smoke test

The minimal test project in [`godot/pi_hardware_smoke/`](../../../../godot/pi_hardware_smoke/) was exported as a
66 MiB Linux ARM64 executable using the official Godot 4.8 ARM64 export
templates.

With the native VC4 driver, renderer initialization fails:

```text
EGL driver name: vc4
GL renderer: VC4 V3D 2.1
ERROR: Can't create an EGL context. Error code: 12293
ERROR: Could not initialize OpenGL ES.
```

With `LIBGL_ALWAYS_SOFTWARE=1`, the same export starts successfully on the
real HDMI/Wayland display path under a user-local Cage compositor:

```text
OpenGL API OpenGL ES 3.2 Mesa 26.2.8 - Compatibility - Using Device: Mesa - llvmpipe
pi-smoke: scene ready
pi-smoke: display=Wayland
pi-smoke: rendering_driver=opengl3_es
pi-smoke: video_adapter=llvmpipe (LLVM 19.1.7, 128 bits)
```

That proves that the exported ARM64 binary and display plumbing are valid.
It does **not** make the Pi 3 a viable GPU-accelerated Godot 4 target. For
actual board-game frame-rate, CPU, and memory numbers, see
[GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD).

## Consequences for `godot/board_games`

- The project cannot rely on GPU acceleration from VideoCore IV for a normal
  Godot 4 compatibility-renderer build.
- If a Godot 4 scene starts, it will be through Mesa `llvmpipe` software
  rendering, not the GPU.
- Software rendering consumes the same four Cortex-A53 CPU cores needed for
  scene logic, audio, networking, WebRTC, Firebase, and Rust GDExtensions.
- It also increases pressure on the already tight 1 GB RAM budget.
- A 30 or 60 fps estimate based on GPU-accelerated 2D rendering is invalid;
  only measurements from the actual software-rendered configuration count.
- The Game HAT does not change this limitation; it is a display/input/battery
  accessory, not a GPU upgrade.

## Remaining verification before more Pi 3 work

Completed:

1. Produced a simple Godot 4 Linux ARM64 test export.
2. Ran it with the hardware driver first and recorded renderer failure.
3. Ran it with software rendering forced and confirmed the scene starts.
4. Ran a real exported Spider scene and recorded initial FPS/CPU/RAM numbers
   in
   [GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD).

Still required before accepting or rejecting the Pi 3 for gameplay:

1. Measure startup time and interactive card dragging in a release build.
2. Test the real HDMI/Wayland path rather than only Xvfb.
3. Test the menu → game → rematch flow and networked play if local play looks
   viable.

If software rendering is too slow, the realistic hardware choices are a
Raspberry Pi 4/5 or another small ARM/x86 device with OpenGL ES 3.0+ or
Vulkan support. Moving the project back to Godot 3.x/GLES2 would be a
separate port, not a trivial fallback.

## References

- Godot system requirements:
  <https://docs.godotengine.org/en/stable/about/system_requirements.html>
- Godot 4 renderer overview:
  <https://docs.godotengine.org/en/4.8/tutorials/rendering/renderers.html>
- Raspberry Pi VC4/V3D driver update:
  <https://www.raspberrypi.com/news/vc4-and-v3d-opengl-drivers-for-raspberry-pi-an-update/>
- Mesa VC4 documentation:
  <https://docs.mesa3d.org/drivers/vc4.html>
