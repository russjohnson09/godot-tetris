//! Chinese checkers core game logic, independent of any display
//! layer.
//!
//! This crate owns the rules for Chinese checkers on the classic
//! 121-hole star board: cube-coordinate board geometry
//! (`board.rs`), steps and chain jumps with the no-re-jumping and
//! no-revisiting turn restrictions, 2/3/4/6-player setups, winning
//! by filling the opposite point, threefold-repetition draws, and
//! undo. Front-ends drive it one step at a time (which makes jump
//! chains natural to play), or with whole [`Turn`]s from
//! [`ChineseCheckersGame::legal_turns`].
//!
//! Background: <https://en.wikipedia.org/wiki/Chinese_checkers>

pub mod ai;
pub mod board;
pub mod game;

pub use ai::best_turn;
pub use board::{Corner, Cube, all_holes};
pub use game::{
    ChineseCheckersGame, GameStatus, MoveError, Step, StepOutcome, Turn, corners_for_count, holes,
};
