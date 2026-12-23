//! CRT edge-warping (barrel distortion) shader as a Godot 4 GDExtension, written in Rust with
//! [godot-rust](https://godot-rust.github.io/book/intro/).
//!
//! The extension exposes one node, [`CrtWarpRect`]: a `ColorRect` subclass
//! that installs a [`ShaderMaterial`] running the embedded canvas-item
//! shader in `src/crt_warp.gdshader`. The shader samples `SCREEN_TEXTURE`,
//! so it warps the entire view behind the node — including any child elements
//! — rather than just the rect's own texture.

// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// but generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use godot::classes::{ColorRect, IColorRect, Material, Shader, ShaderMaterial};
use godot::prelude::*;

struct CrtWarpShader;

#[gdextension]
unsafe impl ExtensionLibrary for CrtWarpShader {}

const SHADER_CODE: &str = include_str!("crt_warp.gdshader");

const DEFAULT_CURVATURE: f64 = 2.0;
const DEFAULT_VIGNETTE_INTENSITY: f64 = 0.4;
const DEFAULT_SCANLINES_ENABLED: bool = true;
const DEFAULT_SCANLINE_DENSITY: f64 = 800.0;

fn clamp_curvature(curvature: f64) -> f64 {
    if curvature.is_nan() {
        DEFAULT_CURVATURE
    } else {
        curvature.clamp(0.0, 10.0)
    }
}

fn clamp_vignette_intensity(vignette: f64) -> f64 {
    if vignette.is_nan() {
        DEFAULT_VIGNETTE_INTENSITY
    } else {
        vignette.clamp(0.0, 1.0)
    }
}

fn clamp_scanline_density(density: f64) -> f64 {
    if density.is_nan() {
        DEFAULT_SCANLINE_DENSITY
    } else {
        density.clamp(100.0, 2000.0)
    }
}

/// A `ColorRect` that renders CRT edge-warping (barrel distortion), scanlines,
/// and vignette effects.
#[derive(GodotClass)]
#[class(base = ColorRect)]
pub struct CrtWarpRect {
    base: Base<ColorRect>,

    #[export(range = (0.0, 10.0, 0.1))]
    #[var(get, set = set_curvature)]
    curvature: f64,

    #[export(range = (0.0, 1.0, 0.01))]
    #[var(get, set = set_vignette_intensity)]
    vignette_intensity: f64,

    #[export]
    #[var(get, set = set_scanlines_enabled)]
    scanlines_enabled: bool,

    #[export(range = (100.0, 2000.0, 10.0))]
    #[var(get, set = set_scanline_density)]
    scanline_density: f64,

    material: Option<Gd<ShaderMaterial>>,
}

#[godot_api]
impl IColorRect for CrtWarpRect {
    fn init(base: Base<ColorRect>) -> Self {
        Self {
            base,
            curvature: DEFAULT_CURVATURE,
            vignette_intensity: DEFAULT_VIGNETTE_INTENSITY,
            scanlines_enabled: DEFAULT_SCANLINES_ENABLED,
            scanline_density: DEFAULT_SCANLINE_DENSITY,
            material: None,
        }
    }

    fn ready(&mut self) {
        self.apply_params();
        godot_print!("CrtWarpRect ready (curvature = {})", self.curvature);
    }
}

#[godot_api]
impl CrtWarpRect {
    #[func]
    fn set_curvature(&mut self, curvature: f64) {
        self.curvature = clamp_curvature(curvature);
        self.apply_params();
    }

    #[func]
    fn set_vignette_intensity(&mut self, vignette_intensity: f64) {
        self.vignette_intensity = clamp_vignette_intensity(vignette_intensity);
        self.apply_params();
    }

    #[func]
    fn set_scanlines_enabled(&mut self, scanlines_enabled: bool) {
        self.scanlines_enabled = scanlines_enabled;
        self.apply_params();
    }

    #[func]
    fn set_scanline_density(&mut self, scanline_density: f64) {
        self.scanline_density = clamp_scanline_density(scanline_density);
        self.apply_params();
    }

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
            material.set_shader_parameter("curvature", &self.curvature.to_variant());
            material
                .set_shader_parameter("vignette_intensity", &self.vignette_intensity.to_variant());
            material
                .set_shader_parameter("scanlines_enabled", &self.scanlines_enabled.to_variant());
            material.set_shader_parameter("scanline_density", &self.scanline_density.to_variant());
        }
    }

    #[func]
    fn get_shader_material(&mut self) -> Option<Gd<ShaderMaterial>> {
        self.apply_params();
        self.material.clone()
    }

    #[func]
    fn get_shader_code(&self) -> GString {
        SHADER_CODE.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_curvature_stays_in_range() {
        assert_eq!(clamp_curvature(-1.0), 0.0);
        assert_eq!(clamp_curvature(2.0), 2.0);
        assert_eq!(clamp_curvature(15.0), 10.0);
        assert_eq!(clamp_curvature(f64::NAN), DEFAULT_CURVATURE);
    }

    #[test]
    fn shader_code_is_canvas_item() {
        assert!(SHADER_CODE.contains("shader_type canvas_item;"));
        assert!(SHADER_CODE.contains("uniform float curvature"));
        assert!(SHADER_CODE.contains("crt_curve"));
    }
}
