// The godot macros (`GodotClass` derive / `#[godot_api]`) generate
// registration closures returning `Result<_, godot::meta::error::CallError>`;
// that error type is large but generated code we cannot shrink, so allow it.
#![allow(clippy::result_large_err)]
// SAFETY: `unsafe impl ExtensionLibrary` is required by godot-rust boilerplate.
#![allow(unsafe_code)]

//! Godot front-end for `platformer_core`: exposes level data to
//! GDScript as plain dictionaries so `godot/platformer` can build
//! the tile map, collision, and entity spawns without duplicating
//! the level format.

use godot::builtin::{PackedByteArray, VarArray, VarDictionary, Vector2i};
use godot::prelude::*;
use platformer_core::{level, tiles::TILE_SIZE, Level};

struct PlatformerGodot;

#[gdextension]
unsafe impl ExtensionLibrary for PlatformerGodot {}

#[derive(GodotClass)]
#[class(base=Node)]
struct PlatformerLevel {
    base: Base<Node>,
}

#[godot_api]
impl INode for PlatformerLevel {
    fn init(base: Base<Node>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl PlatformerLevel {
    /// Number of levels shipped in `platformer_core`.
    #[func]
    fn level_count() -> i64 {
        level::all_levels().len() as i64
    }

    /// Level `index` (0-based) as a dictionary:
    ///   width, height, tile_size  - grid dimensions in tiles/px
    ///   cells                     - PackedByteArray, row-major
    ///                               `Cell::to_byte()` values
    ///   player_spawn, goal        - Vector2i tile coordinates
    ///   enemies                   - Array of {kind, col, row}
    ///   platforms                 - Array of {kind, col, row};
    ///                               kind 1 horizontal, 2 vertical
    /// Returns an empty dictionary for an out-of-range index.
    #[func]
    fn load_level(index: i64) -> VarDictionary {
        let levels = level::all_levels();
        let Some(level) = usize::try_from(index).ok().and_then(|i| levels.get(i)) else {
            return VarDictionary::new();
        };
        level_to_dictionary(level)
    }
}

fn level_to_dictionary(level: &Level) -> VarDictionary {
    let mut dict = VarDictionary::new();
    dict.set("width", level.width as i64);
    dict.set("height", level.height as i64);
    dict.set("tile_size", TILE_SIZE as i64);

    let bytes: Vec<u8> = level.cells.iter().map(|cell| cell.to_byte()).collect();
    let cells = PackedByteArray::from(bytes.as_slice());
    dict.set("cells", &cells);

    dict.set(
        "player_spawn",
        Vector2i::new(level.player_spawn.0 as i32, level.player_spawn.1 as i32),
    );
    dict.set(
        "goal",
        Vector2i::new(level.goal.0 as i32, level.goal.1 as i32),
    );

    let mut enemies = VarArray::new();
    for spawn in &level.enemies {
        let mut enemy = VarDictionary::new();
        enemy.set("kind", spawn.kind as i64);
        enemy.set("col", spawn.col as i64);
        enemy.set("row", spawn.row as i64);
        enemies.push(&enemy);
    }
    dict.set("enemies", &enemies);

    let mut platforms = VarArray::new();
    for spawn in &level.platforms {
        let mut platform = VarDictionary::new();
        platform.set("kind", spawn.kind as i64);
        platform.set("col", spawn.col as i64);
        platform.set("row", spawn.row as i64);
        platforms.push(&platform);
    }
    dict.set("platforms", &platforms);

    dict
}
