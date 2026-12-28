# TriPeaks Godot 4 proof of concept

> **Historical note:** both this Godot 4 PoC and `godot/tripeaks_godot3`
> have been removed (the TriPeaks GDNative code merged into
> `godot/board_games_godot3/rust`). This doc is kept as the record of the
> GLES3-vs-GLES2 comparison.

## Purpose

This project is the Godot 4 counterpart to `godot/tripeaks_godot3`. It keeps
the same 480×320 TriPeaks scene, keyboard controls, card art scale, sounds,
seeded rules behavior, and performance-logging scripts so the two engines can
be compared on a Raspberry Pi 3 without comparing unrelated game scenes.

The rules implementation is the existing Godot 4 `TriPeaksCore` GDExtension
in `rust/tripeaks/tripeaks_godot`; Godot 4 cannot load the Godot 3 GDNative
library used by `tripeaks_godot3`.

## Renderer intent

Godot 4 uses the Compatibility renderer. On a Raspberry Pi 3 this cannot use
the VideoCore IV GPU because the GPU exposes only OpenGL ES 2.0, while Godot
4 Compatibility requires OpenGL ES 3.x / OpenGL 3.3. The run scripts therefore
default to Mesa CPU rendering (`LIBGL_ALWAYS_SOFTWARE=1`) and the
`opengl3_es` rendering driver. Override the driver with
`TRIPEAKS_RENDERING_DRIVER` when needed.

The project enables `run/low_processor_mode`, matching the Godot 3 proof of
concept. For continuous-rendering FPS comparisons, use
`run-with-health-checks.sh` or `benchmark_xvfb.sh`; both temporarily disable
low-processor mode through `override.cfg`.

## Keyboard controls

The mouse cursor is hidden on a real display.

| Key | Action |
| --- | --- |
| Left/Right or Up/Down | Cycle through legal tableau moves and the stock |
| Tab | Cycle forward through the same actions |
| Enter, keypad Enter, or Space | Play the selected card or draw stock |
| S | Draw from the stock directly |
| U or Backspace | Undo the previous move |
| N | Start a new randomly seeded game |
| Escape | Quit |

## Run the integration test

From the repository root:

```sh
cd godot/tripeaks_godot4
./build.sh   # only needed when the Rust GDExtension is missing/stale
./test.sh
```

`test.sh` uses Godot's headless mode and exits nonzero if a check fails. The
test currently performs 50 checks covering scene loading, GDExtension interop,
28-card tableau construction, deterministic seeded deals, stock/undo behavior,
keyboard selection and activation, card-sound playback setup, legal moves, and
repeat-seed determinism.

A passing run ends with:

```text
ok - all tripeaks godot4 checks passed
```

## Measure on the Pi

For an Xvfb CPU-rendering comparison that is directly comparable to the
existing `tripeaks_godot3/benchmark_xvfb.sh` Xvfb measurement:

```sh
cd godot/tripeaks_godot4
BENCHMARK_SECONDS=20 ./benchmark_xvfb.sh
```

For physical-display logging with process CPU, RSS, FPS, temperature,
frequency, and throttling columns:

```sh
cd godot/tripeaks_godot4
./run-with-health-checks.sh
```

Logs are written to `/tmp/tripeaks-godot4-performance/` by default. Set
`TRIPEAKS_LOG_DIR` to choose another directory. The Godot 3 counterpart writes
to `/tmp/tripeaks-godot3-performance/`.

Important comparison caveat: Xvfb cannot use the Pi 3's GLES2 GPU, so an Xvfb
A/B run mostly compares Godot 3 CPU rendering with Godot 4 CPU rendering. The
decision-relevant measurement is the physical display path: Godot 3/GLES2 can
use VideoCore IV there, while Godot 4 must still use llvmpipe CPU rendering.

## Current validation status

The headless integration test passes locally under Godot
`4.8.stable.official.6b1d9928d` with the debug Windows `tripeaks_godot`
GDExtension. Raspberry Pi FPS/CPU/RSS measurements have not been recorded in
this document yet; do not treat the Godot 4 copy as evidence until those
numbers are collected on the target hardware.
