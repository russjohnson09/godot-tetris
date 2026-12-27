# Godot 3 vs Godot 4: TriPeaks A/B benchmark on the Pi 3B

This records the scene-matched A/B comparison called for in
[`GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD`](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD):
run the near-identical `godot/tripeaks_godot3/` and
`godot/tripeaks_godot4/` projects on the same Pi 3B and compare FPS, CPU,
RSS, temperature, frequency, and throttling.

**Bottom line: Godot 3 with its GLES2 backend wins decisively on this
hardware** (native GPU, ~1/4 the CPU, ~half the RAM, stable frame pacing),
so the repository is standardizing on **Godot 3 for the Pi 3B board-game
build for now**.

## Test setup

- Raspberry Pi 3 Model B, aarch64 Debian trixie, Mesa 26.2.8
- Under-voltage throttling active in both runs (`throttled=0x50005`), ARM
  clock capped at 600 MHz — a power-supply issue, not a game issue
- **Godot 4**: `godot/tripeaks_godot4/` **release** Linux ARM64 export
  (Godot 4.8 stable + Rust GDExtension), `--rendering-driver opengl3_es`,
  Mesa **llvmpipe** software rendering (`OpenGL ES 3.2 Mesa 26.2.8 —
  llvmpipe`), virtual display (Xvfb), perf harness
  (`run_exported.sh` + `pi/perf_monitor.py`), 43 samples
- **Godot 3**: `godot/tripeaks_godot3/` (Godot 3.6 stable), native GPU
  path (`OpenGL ES 2.0 Renderer: VC4 V3D 2.1`), physical display with
  vsync, perf harness, 47 samples

Raw artifacts (latest runs):

```text
Godot 4: /tmp/tripeaks-godot4-performance/engine-20261227-003959.log
        /tmp/tripeaks-godot4-performance/performance-20261227-003959.csv
Godot 3: /tmp/tripeaks-godot3-performance/engine-20261227-004216.log
        /tmp/tripeaks-godot3-performance/performance-20261227-004216.csv
```

## Results

| Metric | **Godot 4** (exported release, llvmpipe) | **Godot 3** (3.6, native VC4) |
|---|---:|---:|
| Renderer | llvmpipe — software GL ES 3.2 | VC4 V3D 2.1 — native GL ES 2.0 |
| FPS mean / median | 69.2 / 60 | 32.8 / 33 |
| FPS range (stdev) | 1–146 (38.3) | 29–36 (1.8) |
| CPU mean / max | 157.8% / 337.4% | 44.3% / 97.2% |
| RSS mean / max | 251.9 / 266.0 MiB | 129.6 / 134.7 MiB |
| MemAvailable (min) | 427.2 MiB | 409.3 MiB |
| Max temperature | 52.1 °C | 51.5 °C |

CPU percentages are process CPU where 100% = one fully used core (the Pi 3B
has 400% total across four cores).

## Analysis

- **The rendering path is the whole story.** The Pi 3B's VideoCore IV is
  GLES2-only; Godot 4's Compatibility renderer requires GLES3, so it falls
  back to Mesa llvmpipe and rasterizes every pixel on the CPU cores (see
  [`gles3_vs_gles2/`](gles3_vs_gles2/)). Godot 3's GLES2 backend uses the
  real GPU.
- **CPU**: llvmpipe costs ~3.5× (158% vs 44% average; 337% vs 97% peak) —
  less headroom for audio, Firebase/WebRTC, and OS work, and more
  thermal/throttling risk.
- **Memory**: Godot 4 uses ~2× RSS (252 vs 130 MiB). Both fit in 904 MiB,
  but Godot 4 leaves less headroom.
- **Frame pacing**: Godot 3 is vsync-locked and steady (29–36, stdev 1.8).
  Godot 4's FPS is high on average but wildly variable (1–146, stdev 38.3)
  — llvmpipe hitches are visible as single-digit spikes in the engine log.
- Godot 3 startup noise (`GLXBadFBConfig` ×2, `DRI_PRIME` message, shadow
  atlas clamped to 2048²) is the engine probing and clamping to hardware
  limits; it recovers to VC4 and runs normally.

## Caveats

- **Not a clean FPS apples-to-apples**: Godot 4 ran under Xvfb (no real
  vsync → uncapped FPS), Godot 3 on the physical display (vsync-capped at
  the ~33 Hz display refresh). The CPU/RAM comparison is still valid — it
  is dominated by software vs native-GPU rendering.
- The two projects are separate scenes/scripts (Godot 4 adds a Rust
  GDExtension), so scene complexity differs slightly.
- Both runs were under-voltage throttled, so absolute numbers understate
  what a healthy PSU would produce.

## Decision

Standardize on **Godot 3 / GLES2** for the board-game build on the Pi 3B
for now:

- The Rust/GDExtension limitations are known and accepted; only a small
  amount of Godot 4 work exists so far, so the downgrade is not a large
  porting task at this point.
- Online play / WebRTC are deferred until local interactive play is solid;
  revisit those only if they actually block the Godot 3 path.

## Related

- [`GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD`](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD) —
  the earlier Godot 4-only software-rendering benchmark this A/B completes
- [`gles3_vs_gles2/`](gles3_vs_gles2/) — why the Pi 3B GPU works only with
  Godot 3's GLES2 generation
- [`GODOT4_GPU_INCOMPATIBILITY.MD`](GODOT4_GPU_INCOMPATIBILITY.MD) — the
  hardware/API incompatibility evidence
- [`RASPBERRY_PI_3.MD`](RASPBERRY_PI_3.MD) — overall Pi 3 deploy-target
  assessment