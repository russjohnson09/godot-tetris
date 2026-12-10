# tv_static_shader — television-static shader Godot extension

A Godot 4 GDExtension written in Rust with [godot-rust](https://godot-rust.github.io/book/intro/)
(`godot` crate `0.2`, the same version every other extension in this repository uses) that
**acts as a shader**: it provides a `TvStaticRect` node which fills itself with animated
television-style static, and ships the same shader code so it can be applied to any other
node. The **intensity of the static is configurable** — in the inspector or from GDScript,
for example to fade a screen into interference, or to show a dead channel.

## Layout

| Path | What it is |
| --- | --- |
| `Cargo.toml` | Single package, `crate-type = ["cdylib"]`, sole dependency `godot = "0.2"` with the `register-docs` feature (so the `///` descriptions below reach the Godot editor; see "Editor descriptions") |
| `src/lib.rs` | The whole extension: the `#[gdextension]` entry point, the `TvStaticRect` node (`#[class(base = ColorRect)]`), and its exported shader properties (`intensity`, `mode`, `block_size`, `wave_frequency`, `wave_speed`) with range-clamping setters. The `///` doc comments on the class, properties and methods are the node's Godot editor descriptions (F1 help, inspector tooltips) |
| `src/tv_static.gdshader` | The canvas-item shader source. Single source of truth: `src/lib.rs` embeds it with `include_str!`, so the built library carries the shader with it and needs no external file at runtime |
| `docs/STATIC_VARIATIONS.MD` | The three static variations (`mode` 0/1/2) in detail: physical background, per-mode description, uniform reference, usage, and tuning recipes |
| `../../godot_tv_static_shader/` | Minimal Godot project that uses the extension (see its `README.MD`), including an identical copy of the shader as `tv_static.gdshader` for the no-extension route below |

## The shader

`shader_type canvas_item`, so it applies to any 2D item (`ColorRect`, `Sprite2D`, `Label`, …):

- The `mode` uniform (`hint_enum`, default `0`) selects one of **three static variations** (see `docs/STATIC_VARIATIONS.MD` for the full description, the physical background in [Noise (video)](https://en.wikipedia.org/wiki/Noise_(video)), and tuning recipes):

  | `mode` | Variation | Look |
  | --- | --- | --- |
  | `0` | Fine Snow (default, the original) | Per-pixel white noise quantized to ~24 steps/second, plus a subtle moving brightness band — the flicker of untuned analog TV |
  | `1` | Blocky Waves | Big posterized blocks (~12 fps) torn sideways in stepped rows, brightened as a diagonal radio-wave front and horizontal interference bands sweep over them — waves arriving, causing interference |
  | `2` | Weak Signal | Even larger, slower blocks (~8 fps) whose brightness and coverage breathe with the traveling waves: in wave troughs the static thins and the image underneath ghosts through, but never clears — a signal almost locking in |

- In modes 1–2 the waves are evaluated once per block and the gain is posterized with the noise, so the static stays made of flat squares while the brightness zones travel; `block_size` (default `8.0`px, doubled internally in mode 2), `wave_frequency` (default `4.0` cycles per 1000px of travel) and `wave_speed` (default `1.5` cycles/second) shape them.
- The rect's own incoming `COLOR` is mixed toward that noise:
  `COLOR.rgb = mix(COLOR.rgb, static_color, intensity)` (× a per-block
  0.45–1.0 wave coverage in mode 2). Alpha is passed through untouched.

`intensity` is a shader uniform (`hint_range(0.0, 1.0, 0.01)`, default `0.75`):

| Value | Effect |
| --- | --- |
| `0.0` | No static — the item shows its normal color/texture |
| `0.5` | Half static, half original image (a "weak signal") |
| `1.0` | Pure television static |

## Using it

### 1. The `TvStaticRect` node (this extension)

Add a `TvStaticRect` node like any `ColorRect`, anchor/size it as you like, and set
`intensity` in the inspector (slider, `0.0`–`1.0`) or from GDScript:

```gdscript
var rect = $TvStaticRect
rect.color = Color(0.05, 0.05, 0.1)  # inherited ColorRect color: the image under the static
rect.intensity = 0.25                # faint interference
rect.mode = 1                        # blocky waves (0 = fine snow, 2 = weak signal)
rect.block_size = 12.0               # chunkier blocks (modes 1-2)
rect.wave_frequency = 6.0            # tighter interference waves
rect.wave_speed = 2.5                # faster-travelling waves
rect.intensity = 1.0                 # full static
```

- Out-of-range values are clamped (`intensity`/`wave_*`/`block_size` to their
  shader hint ranges with `NaN` falling back to the default, `mode` to `0..=2`);
  changes are pushed into the shader uniforms immediately, no scene restart needed.
- The node creates and owns the `ShaderMaterial` it installs on itself. Assigning another
  material to the node is overwritten when the node becomes ready — use
  `rect.get_shader_material()` if you need the installed material (e.g. to share the same
  static with a second rect, or to read back the live `intensity` uniform).
- `rect.get_shader_code()` returns the embedded shader source, for putting the identical
  effect on a plain `Shader` resource (see below).
- The node is not `@tool`, so the static renders at runtime, not in the editor viewport.

### Editor descriptions (F1 help, inspector tooltips)

The `///` doc comments in `src/lib.rs` — on `TvStaticRect` itself, on each
exported property (`intensity`, `mode`, `block_size`, `wave_frequency`,
`wave_speed`) and on `get_shader_material`/`get_shader_code` — are also the
descriptions Godot shows in the editor: press F1 and search for
`TvStaticRect`, or hover an exported property in the inspector. That only
happens because `Cargo.toml` enables godot-rust's `register-docs` feature:
it compiles the comments to editor-help XML and registers them with the
editor as the extension loads (the "Documentation" section of the
[godot-rust book](https://godot-rust.github.io/book/register/classes.html)).
Without the feature the comments are rustdoc-only and the editor shows the
class, its properties and its methods with empty descriptions. The feature
works from Godot 4.3 on, which is why `TvStaticShader.gdextension` declares
`compatibility_minimum = 4.3`; it adds no runtime dependency (the XML is only
registered at editor init level, never in exported games). Note Godot does
not list property setters/getters as individual methods in help, so their
editor text is the property description above — the setter doc comments in
`src/lib.rs` document the same clamping for rustdoc readers.

### 2. The `.gdshader` file, on any `CanvasItem` (no extension needed at runtime)

Copy `src/tv_static.gdshader` (the demo project has it as `tv_static.gdshader`) into your
project and put it on a `ShaderMaterial`:

```gdscript
var material := ShaderMaterial.new()
material.shader = load("res://tv_static.gdshader")
material.set_shader_parameter("intensity", 0.5)
some_sprite.material = material
```

Note this file is a copy of the extension's embedded shader — if you edit one, edit the
other. The demo's `main.gd` asserts at runtime that the embedded code and the file match.

## Build for your editor (host)

From the repository root:

```bash
cargo build --manifest-path rust/tv_static_shader/Cargo.toml
cargo build --release --manifest-path rust/tv_static_shader/Cargo.toml   # optional
# Linux:   rust/tv_static_shader/target/debug/libtv_static_shader.so
# Windows: rust/tv_static_shader/target/debug/tv_static_shader.dll
```

**Build before opening the project in Godot.** If the library is missing, Godot replaces
`TvStaticRect` with an invisible placeholder and `main.gd` fails — that symptom means
"extension not built", not a broken scene (the same caveat as `godot_example_extension`).

Then open `godot_tv_static_shader/` in Godot 4.x and press Play, or run it headlessly
(Linux: `godot-4`; Windows: the `Godot_*.exe` console build):

```bash
godot --headless --import --path godot_tv_static_shader   # once, to register the extension
godot --headless --path godot_tv_static_shader --quit-after 180
```

Expected output (also exercises the clamping setter and the standalone shader file):

```
TvStaticRect ready (intensity = 1)
initial intensity: 1.0
clamped intensity: 1.0
extension material present: true
extension shader intensity param: 1.0
restored intensity: 0.85
shader param after restore: 0.85
blocky waves mode: 1
clamped mode: 2
clamped block size: 32.0
block size: 12.0
wave frequency: 6.0
wave speed: 2.5
weak signal mode: 2
mode shader param: 2
embedded shader code length: 7070
standalone shader file intensity param: 0.3
standalone shader file mode param: 2
embedded code matches shader file: true
TV static demo ready
```

## Adding it to another Godot project

1. Build this crate (above) and copy the `.gdextension` file +
   `godot_tv_static_shader/TvStaticShader.gdextension` into your project, adjusting the
   `res://../rust/tv_static_shader/...` library paths to wherever you place the built
   libraries (host debug/release are listed; add `android.*.arm64` entries pointing at a
   `cargo-ndk` build of this crate — see `rust/example_godot_extension/Dockerfile.android`
   for the pattern — if you ship on Android).
2. Add a `TvStaticRect` node to a scene, or use the `.gdshader` file route above.

## Troubleshooting

- **`TvStaticRect` is an invisible placeholder / "class not found"** — the host library for
  your OS/editor was not built, or is not at the path the `.gdextension` file declares.
  Re-run the host `cargo build` above.
- **Rect shows its flat `color` with no static, and `intensity` reads correctly** — the
  shader failed to compile (check the Godot log for shader errors) or another material was
  assigned to the node after `ready()`; the node overwrites materials it does not own.
- **`TvStaticRect` has no descriptions in F1 help / no inspector tooltips** — the extension
  was built without the `register-docs` feature (check `Cargo.toml`), or the editor is
  older than Godot 4.3 (`compatibility_minimum = 4.3`). Rebuild the extension and reopen
  the project in a current editor.
- **Static does not animate** — you are looking at the editor viewport or a paused tree:
  the noise is driven by the shader's `TIME`, so it only advances while the game runs and
  the tree is not paused (increase `Engine.time_scale` misuse aside, `TIME` itself cannot
  be set from GDScript).

## Verification

- `cargo build` (debug and `--release`) and `cargo test` (intensity/mode/wave
  clamping, shader source shape including all three mode variations) pass;
  `cargo fmt --check` clean. `cargo clippy` reports only the pre-existing
  `godot_api` macro-generated `result_large_err` warnings that every other extension in
  this repository also produces; no `#[allow]` was added.
- Editor descriptions verified against Godot 4.7.2 (headless): before the
  `register-docs` feature, `godot --editor --gdextension-docs --doctool <dir>`
  on this project produced a `TvStaticRect.xml` with empty brief description,
  member and method descriptions. With the feature, the XML generated from
  the doc comments (captured from inside Godot for the check, not shipped)
  merged into that doctool output fills every one of them — class brief +
  description, all five exported properties, and `get_shader_material` /
  `get_shader_code` — while the generated types/defaults stay intact, which
  is the same merge the editor performs for F1 help and tooltips. (A plain
  `cargo test` cannot assert this: the generated XML needs a live Godot
  engine to build, so there is deliberately no unit test for it here.)
- Headless Godot run prints the expected block above, including the runtime-clamped
  intensity actually landing in the shader uniform.
- Rendered under Xvfb with real OpenGL (Mesa llvmpipe): no shader compile errors in the
  log, and a temporary capture harness (not shipped) confirmed all three modes —
  the pixels animate between captures 0.37 s apart, mode 0 is fine per-pixel snow,
  and modes 1–2 are flat blocky squares whose brightness/coverage zones travel with
  the waves (mode 2's troughs show the underlying color ghosting through).
