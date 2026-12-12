//! Scrabble core game logic, independent of any display layer.
//!
//! Two-player Scrabble on the standard 15x15 board: the official
//! 100-tile distribution, premium squares, letter/word premiums,
//! cross-word validation, 50-point bingos, tile exchanges and
//! passes, and the official end-of-game adjustments (going out
//! with an empty rack, or six consecutive scoreless turns). Word
//! validity uses the built-in common-words lexicon in
//! [`dictionary`] — a casual-game list, not an official tournament
//! lexicon.
//!
//! Front-ends drive turns with [`ScrabbleGame::play`],
//! [`ScrabbleGame::exchange`] and [`ScrabbleGame::pass_turn`], preview
//! a play's score with [`ScrabbleGame::score_play`], and can let
//! [`best_play`] choose a move.
//!
//! Background: <https://en.wikipedia.org/wiki/Scrabble>

pub mod ai;
pub mod board;
pub mod dictionary;
pub mod game;

pub use ai::best_play;
pub use board::{
    BINGO_BONUS, BOARD_SIZE, CENTER, MAX_SCORLESS_TURNS, Premium, RACK_SIZE, letter_value,
    premium_at, tile_distribution,
};
pub use dictionary::is_word;
pub use game::{MoveError, PlacedTile, Play, RackTile, ScrabbleGame};
