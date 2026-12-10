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
/// [`TvStaticRect::get_shader_material`] to tweak the installed material,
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

    /// The material this node creates and owns. `None` until first needed
    /// (lazily created by `apply_intensity`), because a `ShaderMaterial`
    /// must be built on a fully constructed node, not inside `init`.
    material: Option<Gd<ShaderMaterial>>,
}

#[godot_api]
impl IColorRect for TvStaticRect {
    fn init(base: Base<ColorRect>) -> Self {
        Self {
            base,
            intensity: DEFAULT_INTENSITY,
            material: None,
        }
    }

    fn ready(&mut self) {
        // Install the material and sync the current intensity (which the
        // scene may have set before `ready` ran) into the shader uniform.
        self.apply_intensity();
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
        self.apply_intensity();
    }

    /// Creates the owned `ShaderMaterial` + `Shader` pair on first use,
    /// installs it on this node, and copies `self.intensity` into the
    /// shader's `intensity` uniform. Idempotent: a later call just
    /// re-syncs the uniform.
    fn apply_intensity(&mut self) {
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
        }
    }

    /// The `ShaderMaterial` installed on this node, creating it first if
    /// needed. GDScript can use it to drive the same static effect from
    /// other nodes (e.g. assign it to a second `ColorRect`), or to inspect
    /// the live `intensity` uniform — note the node re-syncs that uniform
    /// from its own `intensity` property whenever the property is set.
    #[func]
    fn get_shader_material(&mut self) -> Option<Gd<ShaderMaterial>> {
        self.apply_intensity();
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
}
