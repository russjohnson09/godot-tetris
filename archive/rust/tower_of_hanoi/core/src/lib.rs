//! Tower of Hanoi core game logic, independent of any display layer.
//!
//! The Tower of Hanoi is a classic puzzle where disks of different sizes
//! are stacked on three pegs. The goal is to move the entire stack from
//! the leftmost peg to the rightmost peg following these rules:
//! - Only one disk can be moved at a time.
//! - Each move consists of taking the upper disk from one of the stacks
//!   and placing it on top of another stack.
//! - No larger disk may be placed on top of a smaller disk.
//!
//! This crate provides the pure game logic; front-ends (like the ggez
//! app in `../app`) handle rendering and input.

pub mod game;

pub use game::{GameState, HanoiGame, MoveError, PEG_COUNT};
