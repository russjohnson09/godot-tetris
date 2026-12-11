# TV static variations

The `tv_static.gdshader` shader (embedded in the Rust `TvStaticRect`
extension in `src/lib.rs`, and copied to
`godot_tv_static_shader/tv_static.gdshader`) offers **three selectable
variations of television static**, chosen with the `mode` uniform: the
original fine per-pixel snow, plus two blockier, wave-driven variations —
*Blocky Waves* and *Weak Signal* — for screens that feel like radio or
television waves are arriving but are not quite strong enough to produce a
clear picture.

This document describes each variation, the uniforms that shape it, how to
drive it from the `TvStaticRect` node or from a plain `ShaderMaterial`, and
tuning recipes. The main `../README.MD` covers the extension as a whole.

## Background: what video noise is

Sources consulted for this design (see [References](#references)):

- [Noise (video)](https://en.wikipedia.org/wiki/Noise_(video)) — the
  random dot/"snow" pattern an analog receiver shows when no transmission
  signal is obtained. It is the result of electronic noise and radiated
  electromagnetic noise accidentally picked up by the antenna: atmospheric
  sources (including cosmic microwave background radiation and localized
  radio-wave noise from nearby electronics), plus thermal
  (Johnson–Nyquist) noise generated inside the set itself, mostly in the
  first transistor the antenna attaches to. The same article notes the
  pattern's many names — "snow", "war of the ants", "salt and pepper",
  "sand storm" — all describing the same flickering dots.
- [White noise](https://en.wikipedia.org/wiki/White_noise) — equal power
  at all frequencies; the flat, hiss-like quality of untuned static.
- [Image noise](https://en.wikipedia.org/wiki/Image_noise) — the broader
  family of unwanted random variation in images.
- [Interference (wave propagation)](https://en.wikipedia.org/wiki/Interference_(wave_propagation))
  — waves from different sources (the wanted signal, stray radio waves)
  superposing constructively and destructively, which is what makes
  interference appear in moving bands rather than uniformly.
- [Cosmic microwave background](https://en.wikipedia.org/wiki/Cosmic_microwave_background)
  — part of the static on an in-between channel is literally the afterglow
  of the Big Bang picked up by the antenna.

The existing shader was a single uniform layer of per-pixel white noise
with a faint rolling band, identical everywhere on the rect — which reads
as flat "TV snow" but not as a *receiving* signal. The two new variations
keep the same hash-based noise but structure it spatially and temporally
the way a weak analog reception looks: coarse blocks (the receiver
struggling to resolve anything), brightness organized into travelling
waves/bands (interfering radio waves superposing), rows tearing sideways
(unstable synchronization), and stretches where the picture almost locks
in before dissolving again — but never fully clears.

These are stylized approximations for games/UI, not a physical simulation
of any specific noise type above; the mapping is:

| Physical idea | Shader approximation |
| --- | --- |
| White/thermal noise floor (fine snow) | Mode 0: per-pixel hash, ~24 fps |
| Coarse, under-resolved reception | Modes 1–2: one noise value per `block_size` block, posterized to 5 levels |
| Radio-wave interference arriving in waves | Diagonal + horizontal travelling sine waves modulating brightness |
| Loss of horizontal sync ("tearing") | Per-row sideways offset of the block pattern, varying with the waves |
| Signal almost locking in, then breaking up | Mode 2: wave mask thins the static coverage to 45% in troughs, never to 0% |
| Rolling CRT brightness band | Mode 0's band; modes 1–2 replace it with the stronger wave field |

## The three variations

`mode` is an `int` uniform with a `hint_enum`, so it appears as a dropdown
on a `ShaderMaterial`; on the `TvStaticRect` node it is an exported
`0..=2` range property (a slider in the inspector) whose description
names the same three values.

### 0 — Fine Snow (default, unchanged)

The original look, preserved exactly so existing scenes and materials do
not change: a per-pixel hash of `FRAGCOORD` plus a frame counter quantized
to ~24 steps/second (`mode_fine_snow` in the shader), multiplied by the
subtle rolling brightness band. Full coverage everywhere; `intensity`
alone controls the mix. `block_size`/`wave_*` have no effect in this mode.

### 1 — Blocky Waves

`mode_blocky_waves`:

- **Big blocks**: one posterized (5-level) noise value per
  `block_size`×`block_size` pixel cell (`block_noise`), refreshed ~12
  times/second — chunkier and slower than fine snow, like a receiver that
  can barely resolve the channel.
- **Row tearing**: the block pattern is sampled with a sideways offset
  (`wave_tear_offset`) that is constant across each block row and quantized
  to whole half-block steps, travelling up the picture as a sine of the row
  index — bands of blocks step left/right in waves instead of sitting on a
  rigid grid, without bending the squares into ribbons.
- **Travelling wavefronts**: brightness is gained up where a diagonal
  wave (`diag_wave`, `wave_frequency` cycles per 1000px of x+y travel,
  travelling at `wave_speed` cycles/second) and horizontal interference
  bands (`horiz_wave`, at twice the spatial frequency so the two patterns
  beat against each other) pass over the blocks. Both waves are evaluated
  once per block (at its centre) and the gain is posterized together with
  the noise, so each block stays one flat square whose brightness zone
  shifts as the wave passes.

Coverage is always full, so at `intensity = 1.0` this is pure blocky
static whose brightness visibly *arrives in waves*.

### 2 — Weak Signal

`mode_weak_signal` — "waves coming in, but not enough for a clear picture":

- **Larger, slower blocks**: `2 × block_size` cells refreshed ~8
  times/second, with the same row-tearing offset.
- **Interference mask**: a weighted blend of the diagonal and horizontal
  waves (evaluated per block) decides how strong each block's static is:
  - at a wave **crest** the blocks are bright and coverage is 100% —
    interference overwhelms the signal;
  - in a wave **trough** brightness drops and coverage thins to 45%, so
    the item's own color/texture ghosts through.
- Because the floor is 45% (and the ghost is seen *through* large moving
  blocks), the underlying image never locks into a clear picture — it
  only teases at one, sweeping across the screen with the waves. This is
  the "signal almost arriving" look: best over an actual picture/texture
  (a sprite, a label, a ColorRect image) rather than a flat color, and at
  `intensity` below 1.0 if you want the average level lower still.

## Uniforms

| Uniform | Type / range | Default | Used by | Meaning |
| --- | --- | --- | --- | --- |
| `intensity` | float `0.0..1.0` | `0.75` | all modes | Mix over the item's own color/texture: `0.0` = unchanged, `1.0` = pure static (in mode 2, scaled per block by the 0.45–1.0 wave coverage) |
| `mode` | int enum `0..2` | `0` | — | `0` Fine Snow, `1` Blocky Waves, `2` Weak Signal |
| `block_size` | float `2.0..32.0` px | `8.0` | 1, 2 | Block edge length; mode 2 doubles it internally |
| `wave_frequency` | float `0.5..20.0` | `4.0` | 1, 2 | Wave spatial frequency: cycles per 1000px of x+y travel for the diagonal wave (per 500px of y for the horizontal bands). A fixed pixel wavelength, so the pattern scale does not stretch with window size |
| `wave_speed` | float `0.0..10.0` | `1.5` | 1, 2 | Wave travel speed in cycles/second; `0.0` freezes the waves |

## Usage

### On the `TvStaticRect` node

All five uniforms are exported properties on the node (with the same
clamping as `intensity`: out-of-range values are clamped, `NaN` becomes
the default), and changes apply immediately:

```gdscript
var rect = $TvStaticRect
rect.mode = 1            # 0 = fine snow, 1 = blocky waves, 2 = weak signal
rect.block_size = 12.0   # chunkier blocks
rect.wave_frequency = 6.0
rect.wave_speed = 2.5
rect.intensity = 0.85
```

### On any `CanvasItem`, via the shader file

```gdscript
var material := ShaderMaterial.new()
material.shader = load("res://tv_static.gdshader")
material.set_shader_parameter("intensity", 0.6)
material.set_shader_parameter("mode", 2)          # weak-signal ghost
material.set_shader_parameter("block_size", 10.0)
material.set_shader_parameter("wave_frequency", 3.0)
material.set_shader_parameter("wave_speed", 1.0)
some_sprite.material = material
```

The demo project (`godot_tv_static_shader/main.gd`) exercises both routes:
it cycles the extension rect through modes 1 and 2 (printing the clamped
values and the live `mode` shader parameter) and puts the standalone
shader file on a plain `ColorRect` in weak-signal mode.

## Tuning recipes

| Look | Settings |
| --- | --- |
| Dead channel (unchanged original) | `mode = 0`, `intensity = 1.0` |
| Faint interference over a picture | `mode = 0`, `intensity = 0.25` |
| Heavy storm of interference | `mode = 1`, `intensity = 1.0`, `block_size = 16`, `wave_frequency = 8`, `wave_speed = 3.5` |
| Weak station almost locking in | `mode = 2`, `intensity = 0.9`, `block_size = 6`, `wave_frequency = 2`, `wave_speed = 0.75` (slow, broad waves; the picture ghosts and tears as they pass) |
| Frozen interference frame (paused broadcast) | `mode = 1` or `2`, `wave_speed = 0.0` (blocks still flicker at 12/8 fps; raise `block_size` for a more frozen feel) |
| Signal fading in/out | Animate `intensity` or `mode` from GDScript/`AnimationPlayer` — e.g. ramp `intensity` 0→1 while switching `mode` 2→1→0 |

## Implementation notes

- Single source of truth, as before: `src/tv_static.gdshader` is embedded
  with `include_str!` in `src/lib.rs`, and the demo project's copy must
  stay byte-identical (the demo asserts this at runtime).
- Each mode is one short helper (`mode_fine_snow`, `mode_blocky_waves`,
  `mode_weak_signal`) returning a `vec4` of static color + coverage;
  `fragment()` only picks one and mixes by `intensity × coverage`.
  Shared helpers: `hash`, `posterize`, `block_noise`, `cell_center`,
  `diag_wave`, `horiz_wave`, `wave_tear_offset`.
- Default `mode = 0`, so existing scenes/materials render exactly as
  before; the new uniforms are ignored by mode 0.
- Modes 1–2 work entirely in pixel space (`FRAGCOORD`): `block_size` is
  in physical pixels, and the waves are evaluated once per block with a
  fixed pixel wavelength (`wave_frequency` cycles per 1000px diagonal /
  500px horizontal travel). Evaluating the waves per pixel instead would
  let the smooth sine gain wash the blocks out into ribbons — per-block
  evaluation with posterized gain is what keeps the squares flat while
  the brightness zones still travel.

## References

- Noise (video) — <https://en.wikipedia.org/wiki/Noise_(video)>
- White noise — <https://en.wikipedia.org/wiki/White_noise>
- Image noise — <https://en.wikipedia.org/wiki/Image_noise>
- Interference (wave propagation) — <https://en.wikipedia.org/wiki/Interference_(wave_propagation)>
- Cosmic microwave background — <https://en.wikipedia.org/wiki/Cosmic_microwave_background>
