# Raspberry Pi GPU use — VC4/V3D, GLES2, CMA and texture memory

How the Pi 3 Model B's GPU actually behaves under Godot 3, what the
memory limits are, and why a scene change used to kill the whole app
with a `SIGSEGV` inside the graphics driver. Verified on the real
console display of the `fix/godot-3-board-games-pi` branch
(`godot/board_games_godot3`).

## Hardware under the hood

| Piece | What it is on this Pi |
|---|---|
| SoC | BCM2837 (Pi 3 Model B Rev 1.2) |
| CPU | 4× ARM Cortex-A53 @ 1.2 GHz (64-bit ARMv8) — modest; single-thread-bound apps feel it |
| GPU | VideoCore IV with a **V3D 2.1** 3D engine, shares memory with the CPU |
| RAM | 1 GB total: `gpu_mem=76M` carve-out for the firmware + ~904 MB for Linux |
| Display | VideoCore drives HDMI directly; GamePi43 target uses 480×320–800×480 class panels |

There is no discrete GPU RAM. Every GPU resource — textures,
framebuffers, vertex buffers, shader code — lives in normal DDR and is
partitioned between the firmware carve-out (`gpu_mem` in
`/boot/firmware/config.txt`), the Linux CMA heap (see below), and
regular process memory.

## The driver stack

```
Godot 3 GLES2 backend
  → Mesa OpenGL ES 2.0 (libgallium)
    → gallium "vc4" userspace driver
      → vc4-drm kernel driver (DRM/KMS, V3D job submission)
        → V3D 2.1 engine
```

- Renderer string Godot prints: `OpenGL ES 2.0 Renderer: VC4 V3D 2.1`.
- `V3D` is the name of VideoCore's 3D block; version 2.1 is the
  Pi 3-era engine (Pi 4 = V3D 4.x "VideoCore VI", Pi 5 = V3D 7.x).
- **llvmpipe** is Mesa's software rasterizer — used automatically when
  no DRM device exists (Xvfb, SSH without X, missing driver). It
  renders on the CPU into ordinary `malloc()` memory, bypassing the
  whole VC4/GEM path. That is why headless Xvfb tests **cannot
  reproduce GPU driver crashes** — always sanity-check rendering on
  the real console display too.
- `LIBGL_ALWAYS_SOFTWARE=1` forces llvmpipe on a real display. It is a
  valid escape hatch, but at 2048×1152 a card scene renders at
  seconds-per-frame — only viable at handheld resolutions (480×320).
- Harmless-looking noise on startup: `GLXBadFBConfig` (GLES3/EGL probe
  failing, expected), `Inconsistent value (1) for DRI_PRIME` (single
  GPU, index 0), `GL_INVALID_VALUE` + "Cannot allocate mipmaps for 3D
  post processing" (Godot probing features the GLES2 driver lacks).

## OpenGL ES reality check

- **GLES2 is the only usable path.** Godot 3 runs fine on it. GLES3
  fails immediately (`GLXBadFBConfig`) — VideoCore IV cannot do ES 3.x
  and Godot 4's Compatibility renderer is out of scope here (see
  `GODOT4_GPU_INCOMPATIBILITY.MD`).
- VC4 GLES2 quirks that matter for assets:
  - NPOT (non-power-of-two) textures have restricted mipmap support —
    keep `flags/mipmaps=false` (Godot's default import) and prefer
    clamped sampling.
  - Max texture size / renderbuffer is 2048×2048 — a 2048×1152 HDMI
    framebuffer fits but leaves little slack for atlases.
  - No real VRAM compression path (see ETC2 section below), so RGBA8
    lossless uploads dominate memory.

## CMA — Contiguous Memory Allocator

**CMA is a reserved slice of normal RAM set aside for allocations that
must be physically contiguous** — i.e. a single unbroken run of
physical pages. The GPU has no MMU for its buffer objects (BOs), so
every texture, framebuffer, and shader BO the V3D engine touches must
come from CMA. Kernel config puts it in a dedicated physical region.

On this Pi (stock Raspberry Pi OS Lite, trixie):

```
CmaTotal:   262144 kB   (256 MB)
CmaFree:     varies     — see below
```

No `cma=` argument in `/proc/cmdline` — 256 MB is the device-tree
default for VC4. Check live usage with:

```sh
grep CmaFree /proc/meminfo
sudo cat /sys/kernel/debug/dri/0/clients   # who owns DRM objects
```

**The trap:** CMA pages may be lent to regular userspace as "movable"
allocations — page cache above all. On a long-running kiosk, Linux
page cache quietly colonizes the CMA region: we measured `CmaFree`
dropping to **8 MB** after heavy use. The kernel migrates those pages
out *on demand*, so the effective GPU budget is "whatever compaction
can reclaim in time", not 256 MB. If the GPU asks faster than the
migrator can move pages, the allocation simply fails.

Diagnostics/recovery:

```sh
sudo sh -c 'sync; echo 3 > /proc/sys/vm/drop_caches'   # evicts page cache from CMA
sudo journalctl -k | grep "Failed to allocate from GEM DMA helper"
```

Raising CMA (`cma=384` in `cmdline.txt`) costs real RAM and needs a
reboot — not worth it on 904 MB.

## The scene-swap crash (fixed in `d483fa9`)

Symptom: pressing into any game from `game_select` on the real console
→ instant process death. `godot.log` just stops mid-frame; backtrace
is 7 frames deep in `libgallium` called from `godot3`.

Mechanism, verified end-to-end:

1. `change_scene_to` frees the menu and instances the board in one
   burst. The old scene's BOs are not yet released while the new
   scene's textures upload.
2. Board scene = 28+ unique card faces at 750×1050 RGBA ≈ **3 MB each,
   ~90 MB of BOs**, plus menu, fonts, framebuffers.
3. Total V3D demand (one process can reach ~150 MB; a stray leftover
   `godot3` client adds its own) plus a page-cache-depleted CMA heap →
   the kernel logs `Failed to allocate from GEM DMA helper` (it even
   purged all ~253 MB of reclaimable BOs) and returns failure.
4. The vc4 gallium driver does **not** check the failed BO allocation
   on this path → NULL dereference → `SIGSEGV`. No Godot-level error,
   no exception to catch.

Why flaky: whether the alloc fails depends on page-cache pressure in
CMA and purge timing, so identical runs alternate crash/survive. All
three observed crashes (19:51 original, menu→TriPeaks, menu→Klondike)
fit this; Xvfb never crashes because llvmpipe doesn't allocate GEM BOs.

Fix applied: `svg/scale=0.5` on all `assets/cards/*.svg.import`
(750×1050 → 375×525) — ~4× smaller card textures, no visible quality
loss at rendered card sizes (~200–300 px). After the fix: 16
consecutive menu↔board swaps on real V3D, clean.

Repro tooling (run inside a `startx` session on a free VT, they need
the real display): `tests/repro_scene_swap.gd`,
`tests/repro_gl_bisect.gd`, `tests/repro_swap_stress.gd`.

## ETC2 / texture compression deep-dive

Could compressed textures have avoided the memory problem? Mostly no,
on this stack:

- **ETC2/EAC** (the modern standard) is only exposed through the
  **GLES3** API. VideoCore IV can't do GLES3 at all, and Godot 3's
  GLES2 backend doesn't request it even where drivers offer the
  `OES_compressed_ETC2` extension.
- **ETC1** is the GLES2-era codec Godot 3 *can* emit — but it has
  **no alpha channel**, which rules it out for card faces and rounded
  corners. Godot falls back to unpacking anyway on drivers without
  native support.
- **S3TC/DXT** needs the patent-encumbered path Mesa ships separately;
  **PVRTC** is PowerVR-only. Neither helps VC4.
- Godot 3 import `compress/mode`: `0` Lossless (uncompressed RGBA —
  what the cards use), `1` Lossy (WebP-like, still decodes to full
  RGBA in GPU memory — saves disk/import size, **not** GPU memory),
  `2` VRAM Compressed (real GPU compression — unavailable for GLES2
  here), `3` VRAM Uncompressed.

So for GLES2-on-VC4 the practical levers are:

| Lever | Effect |
|---|---|
| `svg/scale` in `.svg.import` | Rasterize smaller at import — the big win (~4× per halving) |
| `size_limit` in `.import` | Downscales oversized rasters (e.g. the 2048² checker board) |
| `flags/mipmaps=false` | Avoids ~33% extra texture memory and VC4 NPOT pitfalls |
| Fewer unique faces per scene | Godot caches `load()` per path — unique faces cost unique BOs |
| Smaller canvas/window | Framebuffer BOs scale with pixels (fullscreen 2048×1152 ≈ 27 MB incl. depth) |

`DynamicFont` glyph atlases are the other quiet consumer (~10 .tres
fonts in the board scene) — fewer distinct sizes → fewer atlases.

## Other knobs that influence GPU stability

- `mesa_glthread=false` — disables gallium's threaded command
  submission; useful to rule out submission-thread races when a crash
  trace is unhelpful. (Not the cause here — kernel alloc failures were
  real.)
- `MESA_GL_VERSION_OVERRIDE`, `GALLIUM_DRIVER`, `MESA_DEBUG=1` — Mesa
  diagnostics; `LIBGL_DEBUG=verbose` prints the chosen driver.
- `DRI_PRIME=0` — single GPU; the startup warning is cosmetic.
- Keep one godot process: a killed-but-lingering client still holds
  its BOs (`/sys/kernel/debug/dri/0/clients` shows them).

## Rules of thumb for this project

1. Budget V3D BOs ≈ **≤100 MB** steady-state per app — half the CMA
   region, leaving room for page-cache colonization and transition
   peaks.
2. Minimize allocation *bursts* on scene change: fewer/smaller
   textures beats any ordering trick; freeing first and settling a few
   frames before instancing also lowers the transient peak.
3. Test on the real console (`startx` on a spare VT), not just Xvfb —
   llvmpipe never exercises the VC4 alloc paths.
4. When the log dies mid-write with zero error output, check
   `journalctl -k` for GEM allocation failures — that is the signature
   of this crash class.
