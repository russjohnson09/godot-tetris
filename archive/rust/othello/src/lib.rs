pub mod ai;
pub mod asset_gen;
pub mod game;
// ggez-based rendering only exists on desktop (see the target-gated
// `ggez` dependency in Cargo.toml); the Android Godot extension does not
// need it and must not pull winit/android-activity into the .so.
#[cfg(not(target_os = "android"))]
pub mod render_shared;

#[cfg(test)]
mod tests;
