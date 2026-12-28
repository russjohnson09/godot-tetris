//! Display-independent platformer game data: tile grid, level
//! definitions, and validation. Nothing here touches an engine; the
//! Godot front-end that rendered this data has been removed.

pub mod level;
pub mod tiles;

pub use level::{EnemySpawn, Level, PlatformSpawn};
pub use tiles::{Cell, TILE_SIZE};
