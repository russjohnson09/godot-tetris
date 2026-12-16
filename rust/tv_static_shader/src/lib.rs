//! Television-static shader as a Godot 4 GDExtension, written in Rust with
//! [godot-rust](https://godot-rust.github.io/book/intro/).
//!
//! The extension exposes one node, [`TvStaticRect`]: a `ColorRect` subclass
//! that installs a [`ShaderMaterial`] running the embedded canvas-item
//! shader in `src/tv_static.gdshader` (included below with `include_str!`,
//! so the Rust library is self-contained and the `.gdshader` file is its
//! single source of truth). The shader fills the rect with animated
//! television-style static; the exported `intensity` property
//! (`0.0` = rect unchanged, `1.0` = pure static) is forwarded to the
//! shader's `intensity` uniform and can be changed at any time from the
//! inspector or GDScript:
//!
//! ```gdscript
//! var rect = $TvStaticRect
//! rect.intensity = 0.25   # faint interference over the rect's `color`
//! rect.intensity = 1.0    # full television static
//! ```
//!
//! The same shader code is also shipped as a plain `.gdshader` file in the
//! demo project (`godot_tv_static_shader/tv_static.gdshader`), which can be
//! put on a `ShaderMaterial` attached to any `CanvasItem` — see `README.MD`
//! in this directory for both ways to use it.
//!
//! The shader has three selectable variations (`mode`, also forwarded from
//! this node): `0` fine per-pixel snow (the original), `1` big posterized
//! blocks torn by a sweeping diagonal wave, and `2` a weak-signal ghost
//! whose coverage breathes with traveling interference waves. `block_size`,
//! `wave_frequency` and `wave_speed` shape modes 1–2. See
//! `docs/STATIC_VARIATIONS.MD` for the full description, the physical
//! background (<https://en.wikipedia.org/wiki/Noise_(video)>), and tuning
//! recipes.
//!
//! ## Editor descriptions
//!
//! The `///` doc comments on [`TvStaticRect`], its exported properties and
//! its `#[func]` methods double as the node's descriptions in the Godot
//! editor: with the `register-docs` cargo feature enabled (see
//! `Cargo.toml`), godot-rust converts them to editor-help XML and
//! registers it when the extension loads in the editor, so they appear
//! in F1 help (search "TvStaticRect") and as inspector tooltips on the
//! exported properties. <https://godot-rust.github.io/book/register/classes.html>
//! Without that feature the same comments are rustdoc-only and the
//! editor shows the class with no descriptions.

// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// but generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use godot::classes::{ColorRect, IColorRect, Material, Shader, ShaderMaterial};
use godot::prelude::*;

/// The extension entry point. The `#[gdextension]` attribute generates the
/// `gdext_rust_init` symbol named by `entry_symbol` in the `.gdextension`
/// file (`godot_tv_static_shader/TvStaticShader.gdextension`), which is how
/// Godot finds and loads this library. One per extension; the struct itself
/// is never instantiated.
struct TvStaticShader;

#[gdextension]
unsafe impl ExtensionLibrary for TvStaticShader {}

/// The canvas-item shader source, embedded at compile time from
/// `src/tv_static.gdshader` so the built library carries it with it (no
/// external file needs to be present at runtime).
const SHADER_CODE: &str = include_str!("tv_static.gdshader");

/// Default `intensity` — and the shader uniform's own default — so a rect
/// dropped into a scene shows strong static before anything configures it.
const DEFAULT_INTENSITY: f64 = 0.75;

/// Shader `mode` values (the shader's `hint_enum`: "Fine Snow",
/// "Blocky Waves", "Weak Signal"). `MODE_FINE_SNOW` is the default, so
/// existing scenes and materials behave exactly as before; the middle
/// value (blocky waves) needs no constant of its own.
const MODE_FINE_SNOW: i64 = 0;
const MODE_WEAK_SIGNAL: i64 = 2;

/// Defaults for the wave/block uniforms of modes 1–2, matching the shader
/// uniform defaults (and the inspector ranges in the clamp helpers below).
const DEFAULT_BLOCK_SIZE: f64 = 8.0;
const DEFAULT_WAVE_FREQUENCY: f64 = 4.0;
const DEFAULT_WAVE_SPEED: f64 = 1.5;

/// Clamps an intensity to the `0.0..=1.0` range shown in the inspector.
/// `NaN` (which `f64::clamp` would pass through) becomes `0.0`, i.e. "no
/// static", rather than an undefined shader uniform.
fn clamp_intensity(intensity: f64) -> f64 {
    if intensity.is_nan() {
        0.0
    } else {
        intensity.clamp(0.0, 1.0)
    }
}

/// Clamps `value` to `min..=max`; `NaN` (which `f64::clamp` would pass
/// through) becomes `fallback` — the uniform's default — rather than an
/// undefined shader uniform.
fn clamp_or_default(value: f64, min: f64, max: f64, fallback: f64) -> f64 {
    if value.is_nan() {
        fallback
    } else {
        value.clamp(min, max)
    }
}

/// Clamps a shader `mode` to the three `hint_enum` values.
fn clamp_mode(mode: i64) -> i64 {
    mode.clamp(MODE_FINE_SNOW, MODE_WEAK_SIGNAL)
}

/// Clamps `block_size` (pixels per static block in modes 1–2) to the
/// shader uniform's `2.0..=32.0` hint range.
fn clamp_block_size(block_size: f64) -> f64 {
    clamp_or_default(block_size, 2.0, 32.0, DEFAULT_BLOCK_SIZE)
}

/// Clamps `wave_frequency` (cycles per 1000px of wave travel) to `0.5..=20.0`.
fn clamp_wave_frequency(wave_frequency: f64) -> f64 {
    clamp_or_default(wave_frequency, 0.5, 20.0, DEFAULT_WAVE_FREQUENCY)
}

/// Clamps `wave_speed` (wave cycles per second) to `0.0..=10.0`.
fn clamp_wave_speed(wave_speed: f64) -> f64 {
    clamp_or_default(wave_speed, 0.0, 10.0, DEFAULT_WAVE_SPEED)
}

/// A `ColorRect` that renders television-style static instead of a flat
/// color.
///
/// `#[class(base = ColorRect)]` says GDScript sees it as a `ColorRect`
/// subclass, so it can be placed and anchored like any other `ColorRect`
/// (the inherited `color` property is the image the static is mixed over:
/// at `intensity = 0.0` the rect looks exactly like a plain `ColorRect`).
///
/// The node owns the `ShaderMaterial` it installs on itself in `ready()`
/// (and lazily in the `intensity` setter, so values assigned while a scene
/// is being instantiated are honoured too). Setting a different material
/// on the node from the editor/GDScript is therefore overwritten — use
/// `TvStaticRect::get_shader_material` to tweak the installed material,
/// or the standalone `tv_static.gdshader` file on any other `CanvasItem`.
#[derive(GodotClass)]
#[class(base = ColorRect)]
pub struct TvStaticRect {
    base: Base<ColorRect>,

    /// How much of the rect is television static, `0.0` (unchanged `color`)
    /// to `1.0` (pure static). Shown as a slider in the inspector
    /// (`range = (0.0, 1.0, 0.01)`); the custom setter clamps out-of-range
    /// values and forwards the result to the shader's `intensity` uniform
    /// immediately, so edits take effect without restarting the scene.
    #[export(range = (0.0, 1.0, 0.01))]
    #[var(get, set = set_intensity)]
    intensity: f64,

    /// Which static variation to draw: `0` = fine snow (per-pixel, the
    /// original), `1` = blocky waves (big torn blocks brightened by a
    /// diagonal wavefront), `2` = weak signal (larger slower blocks that
    /// thin out in wave troughs so the image almost locks in). Shown as a
    /// `0..=2` slider in the inspector (the shader's `mode` uniform names
    /// the same values "Fine Snow", "Blocky Waves" and "Weak Signal");
    /// out-of-range values are clamped to `0..=2` and forwarded to the
    /// shader's `mode` uniform.
    #[export(range = (0.0, 2.0, 1.0))]
    #[var(get, set = set_mode)]
    mode: i64,

    /// Block edge length in pixels for modes 1–2 (mode 2 uses twice this).
    /// Larger values are chunkier/blockier; clamped to `2.0..=32.0`.
    #[export(range = (2.0, 32.0, 1.0))]
    #[var(get, set = set_block_size)]
    block_size: f64,

    /// Traveling-wave spatial frequency in modes 1–2 (cycles per 1000px
    /// of travel; higher means more, tighter bands). Clamped to
    /// `0.5..=20.0`.
    #[export(range = (0.5, 20.0, 0.1))]
    #[var(get, set = set_wave_frequency)]
    wave_frequency: f64,

    /// Traveling-wave speed in cycles per second in modes 1–2; `0.0`
    /// freezes the waves (the blocks still flicker). Clamped to `0.0..=10.0`.
    #[export(range = (0.0, 10.0, 0.1))]
    #[var(get, set = set_wave_speed)]
    wave_speed: f64,

    /// The material this node creates and owns. `None` until first needed
    /// (lazily created by `apply_params`), because a `ShaderMaterial`
    /// must be built on a fully constructed node, not inside `init`.
    material: Option<Gd<ShaderMaterial>>,
}

#[godot_api]
impl IColorRect for TvStaticRect {
    fn init(base: Base<ColorRect>) -> Self {
        Self {
            base,
            intensity: DEFAULT_INTENSITY,
            mode: MODE_FINE_SNOW,
            block_size: DEFAULT_BLOCK_SIZE,
            wave_frequency: DEFAULT_WAVE_FREQUENCY,
            wave_speed: DEFAULT_WAVE_SPEED,
            material: None,
        }
    }

    fn ready(&mut self) {
        // Install the material and sync the current parameters (which the
        // scene may have set before `ready` ran) into the shader uniforms.
        self.apply_params();
        godot_print!("TvStaticRect ready (intensity = {})", self.intensity);
    }
}

#[godot_api]
impl TvStaticRect {
    /// Custom `intensity` setter, used in both the editor inspector and
    /// from GDScript (`rect.intensity = 0.5`). Clamps the value, then
    /// pushes it into the shader so the change is visible at once.
    #[func]
    fn set_intensity(&mut self, intensity: f64) {
        self.intensity = clamp_intensity(intensity);
        self.apply_params();
    }

    /// Custom `mode` setter (`rect.mode = 1` for blocky waves, `2` for the
    /// weak-signal ghost). Clamps to `0..=2`, then pushes it into the shader.
    #[func]
    fn set_mode(&mut self, mode: i64) {
        self.mode = clamp_mode(mode);
        self.apply_params();
    }

    /// Custom `block_size` setter (pixels per block in modes 1–2). Clamps
    /// to `2.0..=32.0`, then pushes it into the shader.
    #[func]
    fn set_block_size(&mut self, block_size: f64) {
        self.block_size = clamp_block_size(block_size);
        self.apply_params();
    }

    /// Custom `wave_frequency` setter (cycles per 1000px of travel).
    /// Clamps to `0.5..=20.0`, then pushes it into the shader.
    #[func]
    fn set_wave_frequency(&mut self, wave_frequency: f64) {
        self.wave_frequency = clamp_wave_frequency(wave_frequency);
        self.apply_params();
    }

    /// Custom `wave_speed` setter (wave cycles per second). Clamps to
    /// `0.0..=10.0`, then pushes it into the shader.
    #[func]
    fn set_wave_speed(&mut self, wave_speed: f64) {
        self.wave_speed = clamp_wave_speed(wave_speed);
        self.apply_params();
    }

    /// Creates the owned `ShaderMaterial` + `Shader` pair on first use,
    /// installs it on this node, and copies this node's parameters
    /// (`intensity`, `mode`, `block_size`, `wave_frequency`, `wave_speed`)
    /// into the shader uniforms. Idempotent: a later call just re-syncs
    /// the uniforms.
    fn apply_params(&mut self) {
        if self.material.is_none() {
            let mut shader = Shader::new_gd();
            shader.set_code(SHADER_CODE);

            let mut material = ShaderMaterial::new_gd();
            material.set_shader(&shader);

            self.base_mut()
                .set_material(&material.clone().upcast::<Material>());

            self.material = Some(material);
        }

        if let Some(material) = &mut self.material {
            material.set_shader_parameter("intensity", &self.intensity.to_variant());
            material.set_shader_parameter("mode", &self.mode.to_variant());
            material.set_shader_parameter("block_size", &self.block_size.to_variant());
            material.set_shader_parameter("wave_frequency", &self.wave_frequency.to_variant());
            material.set_shader_parameter("wave_speed", &self.wave_speed.to_variant());
        }
    }

    /// The `ShaderMaterial` installed on this node, creating it first if
    /// needed. GDScript can use it to drive the same static effect from
    /// other nodes (e.g. assign it to a second `ColorRect`), or to inspect
    /// the live shader uniforms — note the node re-syncs those uniforms
    /// from its own properties whenever a property is set.
    #[func]
    fn get_shader_material(&mut self) -> Option<Gd<ShaderMaterial>> {
        self.apply_params();
        self.material.clone()
    }

    /// The embedded shader source (`src/tv_static.gdshader`). GDScript can
    /// hand this to a plain `Shader` resource to put the identical effect
    /// on any `CanvasItem` without the `.gdshader` file:
    ///
    /// ```gdscript
    /// var shader := Shader.new()
    /// shader.code = $TvStaticRect.get_shader_code()
    /// var material := ShaderMaterial.new()
    /// material.shader = shader
    /// material.set_shader_parameter("intensity", 0.5)
    /// some_sprite.material = material
    /// ```
    #[func]
    fn get_shader_code(&self) -> GString {
        SHADER_CODE.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_intensity_stays_in_range() {
        assert_eq!(clamp_intensity(-0.5), 0.0);
        assert_eq!(clamp_intensity(0.0), 0.0);
        assert_eq!(clamp_intensity(0.25), 0.25);
        assert_eq!(clamp_intensity(1.0), 1.0);
        assert_eq!(clamp_intensity(1.5), 1.0);
        assert_eq!(clamp_intensity(f64::INFINITY), 1.0);
        assert_eq!(clamp_intensity(f64::NEG_INFINITY), 0.0);
        assert_eq!(clamp_intensity(f64::NAN), 0.0);
    }

    #[test]
    fn shader_code_is_a_canvas_item_shader_with_intensity_uniform() {
        assert!(SHADER_CODE.contains("shader_type canvas_item;"));
        assert!(SHADER_CODE.contains("uniform float intensity"));
        assert!(SHADER_CODE.contains("TIME"));
    }

    #[test]
    fn clamp_mode_stays_in_range() {
        assert_eq!(clamp_mode(-1), MODE_FINE_SNOW);
        assert_eq!(clamp_mode(MODE_FINE_SNOW), MODE_FINE_SNOW);
        assert_eq!(clamp_mode(1), 1); // blocky waves passes through
        assert_eq!(clamp_mode(MODE_WEAK_SIGNAL), MODE_WEAK_SIGNAL);
        assert_eq!(clamp_mode(99), MODE_WEAK_SIGNAL);
    }

    #[test]
    fn clamp_wave_params_stay_in_range() {
        assert_eq!(clamp_block_size(0.0), 2.0);
        assert_eq!(clamp_block_size(12.0), 12.0);
        assert_eq!(clamp_block_size(999.0), 32.0);
        assert_eq!(clamp_block_size(f64::NAN), DEFAULT_BLOCK_SIZE);
        assert_eq!(clamp_wave_frequency(0.0), 0.5);
        assert_eq!(clamp_wave_frequency(20.5), 20.0);
        assert_eq!(clamp_wave_frequency(f64::NAN), DEFAULT_WAVE_FREQUENCY);
        assert_eq!(clamp_wave_speed(-1.0), 0.0);
        assert_eq!(clamp_wave_speed(11.0), 10.0);
        assert_eq!(clamp_wave_speed(f64::NAN), DEFAULT_WAVE_SPEED);
    }

    #[test]
    fn shader_code_has_all_three_static_variations() {
        // The mode enum and its three named variations.
        assert!(SHADER_CODE.contains("hint_enum"));
        assert!(SHADER_CODE.contains("\"Fine Snow\""));
        assert!(SHADER_CODE.contains("\"Blocky Waves\""));
        assert!(SHADER_CODE.contains("\"Weak Signal\""));
        // One helper per variation, selected in `fragment()`.
        assert!(SHADER_CODE.contains("mode_fine_snow"));
        assert!(SHADER_CODE.contains("mode_blocky_waves"));
        assert!(SHADER_CODE.contains("mode_weak_signal"));
        // The blocky/wave machinery: block cells, posterizing, the
        // traveling waves and the row-tearing offset.
        assert!(SHADER_CODE.contains("uniform float block_size"));
        assert!(SHADER_CODE.contains("uniform float wave_frequency"));
        assert!(SHADER_CODE.contains("uniform float wave_speed"));
        assert!(SHADER_CODE.contains("block_noise"));
        assert!(SHADER_CODE.contains("posterize"));
        assert!(SHADER_CODE.contains("diag_wave"));
        assert!(SHADER_CODE.contains("horiz_wave"));
        assert!(SHADER_CODE.contains("wave_tear_offset"));
    }
}
