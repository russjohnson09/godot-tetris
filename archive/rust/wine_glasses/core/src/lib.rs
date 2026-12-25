//! Wine Glasses puzzle core game logic, independent of any display layer.
//!
//! Four wine glasses start upside down. Each turn, the player selects
//! exactly three glasses, which are then inverted (right-side up
//! becomes upside down and vice versa). The goal is to get all four
//! glasses right-side up.
//!
//! The puzzle's trick: flipping three glasses is the same as leaving
//! one glass untouched. To win, each glass must be flipped an odd
//! number of times, which requires an even number of moves — the
//! minimum solution is 4 moves (leave each glass untouched exactly
//! once).
//!
//! This crate provides the pure game logic; front-ends (like the ggez
//! app in `../app`) handle rendering and input.

pub mod game;

pub use game::{FlippedEvent, GameState, GlassCount, WineGlassGame, GLASS_COUNT, OPTIMAL_MOVES};
