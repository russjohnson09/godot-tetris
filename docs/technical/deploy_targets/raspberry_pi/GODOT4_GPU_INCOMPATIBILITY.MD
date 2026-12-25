# Pi 3 GPU incompatibility with Godot 4

The Raspberry Pi 3 deploy notes must not assume that the Pi 3's VideoCore IV
GPU can run this project's Godot 4 `gl_compatibility` renderer. Direct testing
on a Pi 3 Model B shows that it cannot create the OpenGL/OpenGL ES versions
Godot 4 requires using the hardware driver.

## Facts

Godot 4's published minimum graphics requirement is:

- **OpenGL 3.3**, or
- **OpenGL ES 3.0**

on compatible hardware.

The Pi 3 Model B's VideoCore IV hardware driver exposes only older APIs:

- desktop OpenGL: approximately **OpenGL 2.1**
- OpenGL ES: **OpenGL ES 2.0**

This is not the same thing as the `VC4 V3D 2.1` renderer string. `V3D 2.1` is
the VideoCore 3D hardware block version; it does **not** mean the driver
provides OpenGL ES 2.1 or any OpenGL ES 3.x feature set.

## Measured on the target Pi 3

These results were produced on the actual Raspberry Pi 3 Model B target with
Mesa and the VC4 driver:

```text
--- hardware driver ---
GL 2.1 context: GL_VERSION=2.1 Mesa 26.2.8-1~bpo13+0~rpt1
                GL_RENDERER=VC4 V3D 2.1
GL 3.3 context: FAILED

OpenGL ES 2.0 context: GL_VERSION=OpenGL ES 2.0 Mesa 26.2.8-1~bpo13+0~rpt1
                       GL_RENDERER=VC4 V3D 2.1
OpenGL ES 3.0 context: FAILED
```

For comparison, forcing Mesa's software rasterizer exposes modern API levels,
but they are implemented on the CPU rather than by the VideoCore IV GPU:

```text
--- llvmpipe software rendering ---
GL 3.3 context: GL_VERSION=4.6 Mesa 26.2.8-1~bpo13+0~rpt1
                GL_RENDERER=llvmpipe
OpenGL ES 3.0 context: GL_VERSION=OpenGL ES 3.2 Mesa 26.2.8-1~bpo13+0~rpt1
                       GL_RENDERER=llvmpipe
```

Therefore statements such as "`gl_compatibility` maps to OpenGL ES 3.x, which
the Pi 3 GPU supports" are incorrect. The Pi 3 hardware GPU does not satisfy
Godot 4's minimum requirement.

## Consequences for `godot/board_games`

The Pi 3 port should be treated as unproven until a real exported build is
run on the device. In particular:

- The project cannot rely on GPU acceleration from the VideoCore IV for a
  normal Godot 4 compatibility-renderer build.
- If the game starts at all, it will likely be through Mesa `llvmpipe`
  software rendering, not the GPU.
- Software rendering consumes the same four Cortex-A53 CPU cores needed for
  scene logic, audio, networking, WebRTC, Firebase, and Rust GDExtension code.
- It also increases memory pressure on the already tight 1 GB RAM budget.
- A 30 or 60 fps estimate based on GPU-accelerated 2D rendering is not valid
  until measured in this configuration.
- The Game HAT does not change this limitation; it is a display/input/battery
  accessory, not a GPU upgrade.

## Required documentation correction

The main deploy-target document currently says the rendering method is a good
fit because the Pi 3 GPU supports the required API. That claim should be
replaced with wording similar to:

> Godot 4 requires OpenGL 3.3 or OpenGL ES 3.0-class support. The Pi 3's
> VideoCore IV hardware exposes only OpenGL 2.1 / OpenGL ES 2.0, so Godot 4
> cannot use the Pi GPU for the compatibility renderer. Any Pi 3 run is
> expected to depend on Mesa software rendering (`llvmpipe`) and must be
> benchmarked before the target is considered feasible.

## Verification path before more Pi 3 work

Before investing further in cross-compilation, Game HAT input, or UI scaling:

1. Produce the simplest possible Godot 4 Linux ARM64 test export.
2. Run it on the Pi 3 with the hardware driver first and record whether the
   renderer initializes.
3. If needed, repeat with software rendering forced, for example with
   `LIBGL_ALWAYS_SOFTWARE=1`, and record startup cost, memory use, and frame
   rate.
4. Test one real `godot/board_games` scene, not only an empty project.
5. Only then decide whether the Pi 3 remains a useful deploy target.

If software rendering is too slow, the realistic hardware choices are a
Raspberry Pi 4/5 or another small ARM/x86 device with OpenGL ES 3.0+ or
Vulkan support. Moving the project back to Godot 3.x would be a separate,
much larger compatibility decision and should not be assumed as a trivial
fallback.

## References

- Godot Linux download requirements:
  <https://godotengine.org/download/linux/>
- Raspberry Pi BCM2837 processor documentation:
  <https://www.raspberrypi.com/documentation/computers/processors.html>
