//! Peggle core game logic, independent of any display layer.
//!
//! This crate owns the full rules state for a simple Peggle-style
//! game: coloured pegs arranged in patterns, a ball launcher at the
//! top, gravity-affected ball physics with peg collisions, orange
//! pegs that must be cleared to advance, limited balls per level,
//! and score tracking. It has no rendering or windowing dependencies.

pub mod ball;
pub mod game;
pub mod level;
pub mod peg;

pub use ball::Ball;
pub use game::{GameState, PeggleGame};
pub use level::{Level, LevelConfig};
pub use peg::{Peg, PegColor, PegId};
