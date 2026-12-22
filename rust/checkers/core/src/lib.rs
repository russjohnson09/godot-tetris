//! Checkers (English draughts) core game logic, independent of any
//! display layer.
//!
//! This crate owns the full rules state for the standard 8x8 English
//! draughts game: twelve men per side on the dark squares, diagonal
//! steps and jumps, mandatory captures, forced multi-jumps with the
//! same piece, and crowning on the far rank (which ends the turn).
//! It has no rendering or windowing dependencies so the same logic
//! can be driven by the ggez app in `../app`, another front-end, or
//! tests. Front-ends drive one hop at a time:
//! [`CheckersGame::make_step`] moves a piece a single step or jump
//! and reports whether the turn passes or the same piece must jump
//! again (multi-jump); complete legal turns are also enumerated by
//! [`legal_turns`](CheckersGame::legal_turns).
//!
//! Rules summary (English draughts):
//! - Light (light) moves first in this implementation's convention;
//!   pieces are traditionally dark, light, or white, and the
//!   darker-coloured side moves first in tournament play. Here the
//!   bottom side is Light and moves first so the human at the bottom
//!   starts.
//! - A man moves one square diagonally forward to an empty dark
//!   square. A king moves one square diagonally in any direction.
//! - A jump moves over a diagonally adjacent opponent piece onto
//!   the empty square immediately beyond it, removing the jumped
//!   piece. Men jump forward only; kings jump in any direction; any
//!   piece may jump a king.
//! - Jumping is mandatory: if any capture is available, only
//!   captures are legal. After a jump, if the same piece can jump
//!   again it must continue (multi-jump); the player chooses the
//!   piece and the sequence, but must complete the chosen sequence.
//! - A man that reaches the far rank (by a step or a jump) is crowned
//!   and the turn ends immediately; it may not jump back out as a
//!   king in the same turn.
//! - A player wins by capturing all opposing pieces or leaving the
//!   opponent with no legal move.
//!
//! Board coordinates: `(file, rank)` with files `0..8` left-to-right
//! and ranks `0..8` top-to-bottom as seen from Light's side (Light sits
//! at the bottom, ranks 5..8; Dark at the top, ranks 0..3). Only
//! dark squares (`(file + rank) % 2 == 1`) are ever occupied.
//!
//! Background: <https://en.wikipedia.org/wiki/English_draughts>
//! (fetched via the Wikipedia API; see README for the rule notes).

pub mod ai;
pub mod game;

pub use ai::best_turn;
pub use game::{
    BOARD_SIZE, CheckersGame, Color, GameState, Hop, MoveError, Piece, Square, StepOutcome, Turn,
};
