//! `checkers_web` — a dependency-free FFI wrapper over
//! [`checkers_core`] for the static HTML front-end in `html/`.
//!
//! Compiled to `wasm32-unknown-unknown` as a cdylib, the exported
//! `extern "C"` functions below give `html/checkers.js` the whole
//! rules engine — board queries, legal-hop enumeration, single-hop
//! moves with the core's mandatory-capture/multi-jump handling, undo,
//! and the greedy one-ply AI — without wasm-bindgen or any other
//! dependency, so plain `WebAssembly.instantiate` is enough.
//!
//! Calling convention (all integers are `i32`):
//!
//! - Games live in a single-threaded registry; every call takes the
//!   `handle` returned by [`checkers_new`]. `-1` (or `-2` where noted)
//!   means a stale/invalid handle. There is no shared mutable state
//!   between games.
//! - Board squares are `(file, rank)` in `0..8`, matching the core:
//!   rank 0 is the top row (Dark's crownhead), rank 7 the bottom row
//!   (Light's crownhead). Dark moves first.
//! - A packed square is `file | rank << 4`.
//! - A packed hop is `from | to << 8 | capture_flag << 16 |
//!   captured << 17` where `from`/`to`/`captured` are packed squares.
//! - Piece codes: 0 empty, 1 light man, 2 light king, 3 dark man,
//!   4 dark king (same numbering as the Godot front-end).
//! - [`checkers_make_step`] returns a negative [`MoveError`] code on
//!   failure; on success it returns bit flags: bit 0 = must jump
//!   again, bit 1 = turn passed, bit 2 = crowned, bit 3 = captured
//!   (the captured square then sits in bits 8..16).
//! - AI playback: [`checkers_ai_turn`] picks and caches a complete
//!   turn; [`checkers_ai_turn_hop`] reads it back one packed hop at a
//!   time so the page can pace multi-jumps visibly. Read all hops out
//!   *before* applying any of them — applying a hop clears the cache.

use std::cell::RefCell;

use checkers_core::{CheckersGame, Color, MoveError, Piece, Square, Turn, best_turn};

/// Return code when the handle does not name a live game.
const INVALID_HANDLE: i32 = -2;

/// One live game plus the small UI-facing state the rules core does
/// not keep: a hop log (for the last-move highlight and undo pairing)
/// and the most recent AI-chosen turn (for paced playback).
struct WebGame {
    game: CheckersGame,
    move_log: Vec<(Square, Square)>,
    ai_turn: Option<Turn>,
}

thread_local! {
    /// Every live game, indexed by the handle handed to JS. Freed
    /// slots become `None` and are reused by [`checkers_new`].
    static GAMES: RefCell<Vec<Option<WebGame>>> = const { RefCell::new(Vec::new()) };
}

/// Run `f` on the game behind `handle`; `None` when the handle is
/// stale, negative, or out of range.
fn with_game<R>(handle: i32, f: impl FnOnce(&mut WebGame) -> R) -> Option<R> {
    GAMES.with(|games| {
        let mut games = games.borrow_mut();
        let index = usize::try_from(handle).ok()?;
        let web_game = games.get_mut(index)?.as_mut()?;
        Some(f(web_game))
    })
}

/// Pack a board square into one integer: `file | rank << 4`.
fn pack_square((file, rank): Square) -> i32 {
    (file as i32) | ((rank as i32) << 4)
}

/// Pack one hop for JS: from/to squares as packed nibbles in bits
/// 0..16, bit 16 marks a capture whose packed square sits in bits
/// 17..25.
fn pack_hop(from: Square, to: Square, captured: Option<Square>) -> i32 {
    let mut packed = pack_square(from) | (pack_square(to) << 8);
    if let Some(victim) = captured {
        packed |= 1 << 16;
        packed |= pack_square(victim) << 17;
    }
    packed
}

/// `(file, rank)` from raw JS integers; `None` on a negative input
/// (`make_step` reports out-of-board squares itself).
fn to_square(file: i32, rank: i32) -> Option<Square> {
    let file = usize::try_from(file).ok()?;
    let rank = usize::try_from(rank).ok()?;
    Some((file, rank))
}

/// Stable integer per [`MoveError`], negated for the return value.
fn error_code(error: MoveError) -> i32 {
    match error {
        MoveError::GameOver => 1,
        MoveError::InvalidSquare => 2,
        MoveError::WrongColor => 3,
        MoveError::MustContinueJump => 4,
        MoveError::IllegalMove => 5,
        MoveError::Occupied => 6,
        MoveError::IllegalJump => 7,
    }
}

/// 0 for Light, 1 for Dark.
fn color_code(color: Color) -> i32 {
    match color {
        Color::Light => 0,
        Color::Dark => 1,
    }
}

/// Success flags for [`checkers_make_step`].
fn outcome_flags(outcome: checkers_core::StepOutcome) -> i32 {
    let mut flags = 0;
    if outcome.must_jump_again {
        flags |= 1;
    }
    if outcome.turn_passed {
        flags |= 2;
    }
    if outcome.crowned {
        flags |= 4;
    }
    if let Some(victim) = outcome.captured {
        flags |= 8;
        flags |= pack_square(victim) << 8;
    }
    flags
}

/// Create a game in the standard starting position (Dark to move)
/// and return its handle.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_new() -> i32 {
    GAMES.with(|games| {
        let web_game = WebGame {
            game: CheckersGame::new(),
            move_log: Vec::new(),
            ai_turn: None,
        };
        let mut games = games.borrow_mut();
        for (index, slot) in games.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(web_game);
                return index as i32;
            }
        }
        games.push(Some(web_game));
        (games.len() - 1) as i32
    })
}

/// Release a game handle. Unknown handles are ignored.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_free(handle: i32) {
    GAMES.with(|games| {
        if let Ok(index) = usize::try_from(handle)
            && let Some(slot) = games.borrow_mut().get_mut(index)
        {
            *slot = None;
        }
    });
}

/// Restart a game in place (same handle). 0 on success.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_reset(handle: i32) -> i32 {
    with_game(handle, |web_game| {
        web_game.game = CheckersGame::new();
        web_game.move_log.clear();
        web_game.ai_turn = None;
    })
    .map_or(INVALID_HANDLE, |()| 0)
}

/// Piece code on `(file, rank)`: 0 empty (or off-board), 1 light man,
/// 2 light king, 3 dark man, 4 dark king.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_piece_at(handle: i32, file: i32, rank: i32) -> i32 {
    let Some(square) = to_square(file, rank) else {
        return 0;
    };
    with_game(handle, |web_game| match web_game.game.piece_at(square) {
        Some(Piece::Man(Color::Light)) => 1,
        Some(Piece::King(Color::Light)) => 2,
        Some(Piece::Man(Color::Dark)) => 3,
        Some(Piece::King(Color::Dark)) => 4,
        None => 0,
    })
    .unwrap_or(0)
}

/// Whose turn it is: 0 Light, 1 Dark, [`INVALID_HANDLE`] on error.
/// Unchanged mid-multi-jump.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_current_player(handle: i32) -> i32 {
    with_game(handle, |web_game| color_code(web_game.game.current_player)).unwrap_or(INVALID_HANDLE)
}

/// Number of pieces (men and kings) `color` has left; `color` is 0
/// for Light, 1 for Dark (other values count Light).
#[unsafe(no_mangle)]
pub extern "C" fn checkers_piece_count(handle: i32, color: i32) -> i32 {
    let color = if color == 1 {
        Color::Dark
    } else {
        Color::Light
    };
    with_game(handle, |web_game| web_game.game.piece_count(color) as i32).unwrap_or(INVALID_HANDLE)
}

/// Successful hops played so far (multi-jumps count per hop).
#[unsafe(no_mangle)]
pub extern "C" fn checkers_moves_made(handle: i32) -> i32 {
    with_game(handle, |web_game| web_game.game.moves_made as i32).unwrap_or(INVALID_HANDLE)
}

/// 1 once the game has finished, 0 while playing.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_is_game_over(handle: i32) -> i32 {
    with_game(handle, |web_game| i32::from(web_game.game.is_game_over())).unwrap_or(INVALID_HANDLE)
}

/// -1 still playing, 0 Light won, 1 Dark won, [`INVALID_HANDLE`] on
/// error. (The core has no draw rule; a finished game always has a
/// winner.)
#[unsafe(no_mangle)]
pub extern "C" fn checkers_winner(handle: i32) -> i32 {
    match with_game(handle, |web_game| web_game.game.winner()) {
        Some(Some(winner)) => color_code(winner),
        Some(None) => -1,
        None => INVALID_HANDLE,
    }
}

/// 1 when the side to move is mid-multi-jump and must continue with
/// the same piece.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_must_jump_again(handle: i32) -> i32 {
    with_game(handle, |web_game| {
        i32::from(web_game.game.must_jump_again())
    })
    .unwrap_or(INVALID_HANDLE)
}

/// Packed square (`file | rank << 4`) of the piece that must continue
/// a multi-jump, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_jump_from(handle: i32) -> i32 {
    with_game(handle, |web_game| {
        web_game.game.jump_from().map_or(-1, pack_square)
    })
    .unwrap_or(INVALID_HANDLE)
}

/// Number of legal single hops for the side to move (captures only,
/// when a capture exists).
#[unsafe(no_mangle)]
pub extern "C" fn checkers_legal_step_count(handle: i32) -> i32 {
    with_game(handle, |web_game| web_game.game.legal_steps().len() as i32).unwrap_or(INVALID_HANDLE)
}

/// The `index`-th legal hop as a packed hop (see module docs), or -1
/// when out of range.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_legal_step(handle: i32, index: i32) -> i32 {
    with_game(handle, |web_game| {
        let steps = web_game.game.legal_steps();
        usize::try_from(index)
            .ok()
            .and_then(|i| steps.get(i))
            .map_or(-1, |&(from, (to, captured))| pack_hop(from, to, captured))
    })
    .unwrap_or(INVALID_HANDLE)
}

/// Play one hop `(from_file, from_rank) -> (to_file, to_rank)` for
/// the side to move. On success returns the [`outcome_flags`] bits
/// (and records the hop for [`checkers_last_move`]); on failure
/// returns the negated [`error_code`], or [`INVALID_HANDLE`].
#[unsafe(no_mangle)]
pub extern "C" fn checkers_make_step(
    handle: i32,
    from_file: i32,
    from_rank: i32,
    to_file: i32,
    to_rank: i32,
) -> i32 {
    let Some(from) = to_square(from_file, from_rank) else {
        return -error_code(MoveError::InvalidSquare);
    };
    let Some(to) = to_square(to_file, to_rank) else {
        return -error_code(MoveError::InvalidSquare);
    };
    let result = with_game(handle, |web_game| {
        web_game.game.make_step(from, to).inspect(|outcome| {
            web_game.move_log.push((outcome.from, outcome.to));
            web_game.ai_turn = None;
        })
    });
    match result {
        Some(Ok(outcome)) => outcome_flags(outcome),
        Some(Err(error)) => -error_code(error),
        None => INVALID_HANDLE,
    }
}

/// Undo the last hop (including mid-multi-jump state). 1 on success,
/// 0 when there is nothing to undo.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_undo(handle: i32) -> i32 {
    with_game(handle, |web_game| {
        if web_game.game.undo() {
            web_game.move_log.pop();
            web_game.ai_turn = None;
            1
        } else {
            0
        }
    })
    .unwrap_or(INVALID_HANDLE)
}

/// The most recent hop as `from | to << 8` (packed squares), or -1.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_last_move(handle: i32) -> i32 {
    with_game(handle, |web_game| {
        web_game
            .move_log
            .last()
            .map_or(-1, |&(from, to)| pack_square(from) | (pack_square(to) << 8))
    })
    .unwrap_or(INVALID_HANDLE)
}

/// Pick the greedy AI's complete turn for the side to move, cache it
/// for [`checkers_ai_turn_hop`], and return its hop count; -1 when
/// the side has no legal turn (game over or blocked).
#[unsafe(no_mangle)]
pub extern "C" fn checkers_ai_turn(handle: i32) -> i32 {
    with_game(handle, |web_game| {
        match best_turn(&web_game.game, web_game.game.current_player) {
            Some(turn) => {
                let hops = turn.path.len().saturating_sub(1) as i32;
                web_game.ai_turn = Some(turn);
                hops
            }
            None => {
                web_game.ai_turn = None;
                -1
            }
        }
    })
    .unwrap_or(INVALID_HANDLE)
}

/// The `index`-th hop of the cached AI turn as a packed hop, or -1
/// when out of range or no turn is cached. Read every hop before
/// applying them: [`checkers_make_step`] clears the cache.
#[unsafe(no_mangle)]
pub extern "C" fn checkers_ai_turn_hop(handle: i32, index: i32) -> i32 {
    with_game(handle, |web_game| {
        let Some(turn) = &web_game.ai_turn else {
            return -1;
        };
        let Ok(i) = usize::try_from(index) else {
            return -1;
        };
        let (Some(&from), Some(&to)) = (turn.path.get(i), turn.path.get(i + 1)) else {
            return -1;
        };
        pack_hop(from, to, turn.captures.get(i).copied())
    })
    .unwrap_or(INVALID_HANDLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_game_reports_starting_position() {
        let game = checkers_new();
        assert_eq!(checkers_current_player(game), 1); // Dark moves first
        assert_eq!(checkers_is_game_over(game), 0);
        assert_eq!(checkers_piece_count(game, 0), 12);
        assert_eq!(checkers_piece_count(game, 1), 12);
        assert_eq!(checkers_piece_at(game, 0, 5), 1); // light man
        assert_eq!(checkers_piece_at(game, 1, 0), 3); // dark man
        assert_eq!(checkers_piece_at(game, 0, 4), 0); // light square stays empty
        assert_eq!(checkers_piece_at(game, 0, 3), 0);
        assert_eq!(checkers_last_move(game), -1);
        checkers_free(game);
    }

    #[test]
    fn opening_lists_dark_quiet_steps() {
        let game = checkers_new();
        // Seven legal opening hops for Dark (file 7's man has only
        // one diagonal step off the board's edge).
        assert_eq!(checkers_legal_step_count(game), 7);
        for i in 0..7 {
            let hop = checkers_legal_step(game, i);
            assert!(hop >= 0);
            assert_eq!(hop & (1 << 16), 0); // no captures in the opening
        }
        assert_eq!(checkers_legal_step(game, 7), -1);
        checkers_free(game);
    }

    #[test]
    fn make_step_validates_and_records() {
        let game = checkers_new();
        // Light cannot move first.
        assert_eq!(
            checkers_make_step(game, 0, 5, 1, 4),
            -error_code(MoveError::WrongColor)
        );
        // A legal dark hop: flags bit 1 = turn passed.
        let outcome = checkers_make_step(game, 1, 2, 0, 3);
        assert_eq!(outcome & 0b1111, 0b0010);
        assert_eq!(checkers_current_player(game), 0);
        assert_eq!(
            checkers_last_move(game),
            pack_square((1, 2)) | (pack_square((0, 3)) << 8)
        );
        assert_eq!(checkers_undo(game), 1);
        assert_eq!(checkers_last_move(game), -1);
        assert_eq!(checkers_current_player(game), 1);
        checkers_free(game);
    }

    #[test]
    fn ai_turn_exposes_complete_hops() {
        let game = checkers_new();
        let hops = checkers_ai_turn(game);
        assert_eq!(hops, 1); // no captures in the opening: one hop
        let hop = checkers_ai_turn_hop(game, 0);
        assert!(hop >= 0);
        assert_eq!(checkers_ai_turn_hop(game, 1), -1);
        checkers_free(game);
    }

    #[test]
    fn invalid_handles_are_rejected() {
        assert_eq!(checkers_current_player(999), INVALID_HANDLE);
        assert_eq!(checkers_winner(-1), INVALID_HANDLE);
        assert_eq!(checkers_legal_step_count(999), INVALID_HANDLE);
        checkers_free(999); // ignored, must not panic
    }
}
