# crt_warp_shader — CRT edge-warping (barrel distortion) Godot extension

A Godot 4 GDExtension written in Rust with [godot-rust](https://godot-rust.github.io/book/intro/) that provides a `CrtWarpRect` node (`ColorRect` subclass) running a CRT barrel distortion, scanline, and vignette shader.

## Using it

- Place `CrtWarpRect` in a scene.
- Configure `curvature`, `vignette_intensity`, `scanlines_enabled`, and `scanline_density` in the inspector or from GDScript.
- Passes `cargo build --manifest-path rust/crt_warp_shader/Cargo.toml`, `cargo test --manifest-path rust/crt_warp_shader/Cargo.toml` from the repository root.
