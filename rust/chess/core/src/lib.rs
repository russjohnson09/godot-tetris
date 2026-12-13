//! Chess core game logic, independent of any display layer.
//!
//! This crate owns the full rules for standard chess: 8x8 board,
//! pawn moves with double-step, en passant and promotion, castling
//! (with its through-check restrictions), check/checkmate/
//! stalemate detection, and the fifty-move, insufficient-material
//! and threefold-repetition draws. It has no rendering or windowing
//! dependencies; front-ends drive it through
//! [`ChessGame::legal_moves_from`] and [`ChessGame::make_move`].
//!
//! Rules summary:
//! - White moves first. Pawns move one square forward (two from
//!   their starting rank), capture diagonally, and promote on the
//!   last rank (the core generates queen/rook/bishop/knight
//!   promotions as separate moves). En passant is available only
//!   immediately after an enemy pawn double-step.
//! - Castling moves the king two squares toward a rook (and the
//!   rook next to it); it is illegal out of, through, or into
//!   check, or with pieces between. Castling rights are lost when
//!   the king or that rook moves, or the rook is captured.
//! - A move that leaves the mover's own king in check is illegal.
//!   Checkmate (in check, no legal moves) wins; stalemate (no legal
//!   moves, not in check) draws, as do the fifty-move rule,
//!   insufficient material to mate, and threefold repetition.
//!
//! Board coordinates: `(file, rank)`, files `0..8` = a..h, ranks
//! `0..8` top-to-bottom from Black's back rank, so `e2` is `(4, 6)`.
//!
//! Background: <https://en.wikipedia.org/wiki/Chess>

pub mod ai;
pub mod game;

pub use ai::{
    Difficulty, best_move, best_move_with_depth, best_move_with_difficulty,
    best_move_with_difficulty_seeded,
};
pub use game::{
    BOARD_SIZE, CastlingRights, ChessGame, Color, DrawReason, GameStatus, Move, MoveError, Piece,
    PieceKind, square_name,
};
