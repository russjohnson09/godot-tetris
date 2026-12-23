//! Display-independent platformer game data: tile grid, level
//! definitions, and validation. The Godot front-end
//! (`platformer_godot` / `godot/platformer`) renders and simulates
//! this data; nothing here touches the engine.

pub mod level;
pub mod tiles;

pub use level::{EnemySpawn, Level, PlatformSpawn};
pub use tiles::{Cell, TILE_SIZE};
