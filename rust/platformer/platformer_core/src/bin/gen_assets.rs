//! Generates `godot/platformer/assets/tiles.png`, the terrain
//! sprite sheet used by the Godot level builder.
//!
//! The mega-bot pack ships a tileset, but its tiles are authored
//! for a specific demo layout (autotile neighbours we cannot
//! infer reliably), so this project generates a small clean sheet
//! in the same palette instead. Run from the workspace root:
//!
//!   cargo run -p platformer_core --bin gen_assets
//!
// Asset generation utility: panicking on failure to write assets is correct
// here (same policy as othello/src/asset_gen.rs).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//!
//! Output: a 5x1 sheet of 16px tiles, left to right:
//!   0 DIRT_A   1 DIRT_B   2 GRASS_A   3 GRASS_B   4 STONE
//!
//! Tile selection happens in `level.gd`: terrain cells pick
//! grass when the cell above is empty and dirt otherwise, with a
//! deterministic per-cell variant; `=` cells always use STONE.

use image::{ImageBuffer, ImageFormat, Rgba};
use std::path::PathBuf;

const TILE: u32 = 16;
const SHEET_TILES: u32 = 5;

// Palette sampled from the ansimuz mega-bot pack so generated
// terrain sits next to the pack's sprites without clashing.
const DIRT_BASE: Rgba<u8> = Rgba([121, 65, 0, 255]); // brown
const DIRT_DARK: Rgba<u8> = Rgba([88, 48, 18, 255]); // shaded dirt
const DIRT_LIGHT: Rgba<u8> = Rgba([150, 88, 40, 255]); // lit dirt
const GRASS_BASE: Rgba<u8> = Rgba([203, 243, 130, 255]); // light green
const GRASS_MID: Rgba<u8> = Rgba([138, 138, 0, 255]); // olive blades
const GRASS_DARK: Rgba<u8> = Rgba([96, 120, 40, 255]); // deep grass
const EDGE_DARK: Rgba<u8> = Rgba([40, 30, 16, 255]); // under-grass shadow
const STONE_BASE: Rgba<u8> = Rgba([52, 56, 66, 255]); // dark metal
const STONE_LIGHT: Rgba<u8> = Rgba([96, 104, 120, 255]); // metal highlight
const STONE_RIVET: Rgba<u8> = Rgba([170, 180, 200, 255]); // rivets
const STONE_LINE: Rgba<u8> = Rgba([20, 22, 28, 255]); // panel seams

/// Deterministic per-pixel hash -> [0,1). Stable across runs so
/// the sheet is reproducible and both dirt/grass variants differ
/// only by `variant`.
fn hash01(x: u32, y: u32, variant: u32, salt: u32) -> f32 {
    let mut h = x
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(y.wrapping_mul(0x85EB_CA6B))
        .wrapping_add(variant.wrapping_mul(0xC2B2_AE35))
        .wrapping_add(salt.wrapping_mul(0x27D4_EB2F));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h % 1024) as f32 / 1024.0
}

fn dirt_pixel(x: u32, y: u32, variant: u32) -> Rgba<u8> {
    let n = hash01(x, y, variant, 1);
    if n < 0.14 {
        DIRT_DARK
    } else if n > 0.9 {
        DIRT_LIGHT
    } else {
        DIRT_BASE
    }
}

/// Dirt fill tile: brown base with sparse dark/light speckle.
fn paint_dirt(img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, ox: u32, variant: u32) {
    for y in 0..TILE {
        for x in 0..TILE {
            img.put_pixel(ox + x, y, dirt_pixel(x, y, variant));
        }
    }
}

/// Grass-top tile: 5px grass band over the dirt body. Blade
/// streaks use the mid green; the band's lower edge gets a dark
/// shadow row so the surface reads at a glance.
fn paint_grass(img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, ox: u32, variant: u32) {
    for y in 0..TILE {
        for x in 0..TILE {
            let px = if y < 5 {
                // Grass band: mostly light green with vertical
                // mid-green blades and occasional deep tips.
                let blade = hash01(x, y, variant, 7);
                let tip = hash01(x, y, variant, 11);
                if y == 4 {
                    EDGE_DARK
                } else if blade < 0.28 {
                    GRASS_MID
                } else if tip < 0.12 {
                    GRASS_DARK
                } else {
                    GRASS_BASE
                }
            } else {
                dirt_pixel(x, y, variant)
            };
            img.put_pixel(ox + x, y, px);
        }
    }
}

/// Tech/stone block: dark metal face, light top edge, panel
/// seams and corner rivets — used for `=` floating platforms.
fn paint_stone(img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, ox: u32) {
    for y in 0..TILE {
        for x in 0..TILE {
            let px = if x == 0 || y == 0 {
                STONE_LIGHT
            } else if x == TILE - 1 || y == TILE - 1 {
                STONE_LINE
            } else if (x == 4 || x == 11) && (y == 4 || y == 11) {
                STONE_RIVET
            } else if x == 8 || y == 8 {
                STONE_LINE
            } else {
                let n = hash01(x, y, 0, 23);
                if n < 0.1 {
                    STONE_LIGHT
                } else if n > 0.92 {
                    STONE_LINE
                } else {
                    STONE_BASE
                }
            };
            img.put_pixel(ox + x, y, px);
        }
    }
}

fn main() {
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(SHEET_TILES * TILE, TILE);
    paint_dirt(&mut img, 0, 0);
    paint_dirt(&mut img, TILE, 1);
    paint_grass(&mut img, 2 * TILE, 0);
    paint_grass(&mut img, 3 * TILE, 1);
    paint_stone(&mut img, 4 * TILE);

    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../godot/platformer/assets/tiles.png");
    img.save_with_format(&out, ImageFormat::Png)
        .unwrap_or_else(|err| panic!("failed to write {}: {err}", out.display()));
    println!("wrote {}", out.display());
}
