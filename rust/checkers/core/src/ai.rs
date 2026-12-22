//! A simple greedy AI for English draughts (checkers).
//!
//! [`best_turn`] simulates every complete legal turn on a clone of
//! the game and scores the resulting position from the mover's
//! point of view: material dominates (men, then kings), with small
//! bonuses for advancing and for crowning. It is a one-ply baseline
//! for watching a game play itself and for tests, not a solver —
//! like the one-ply player in `rust/othello` and `rust/mancala`.
//!
//! Note: a full multi-jump turn is a single move. Because captures
//! are mandatory and sequences must be completed, `legal_turns`
//! enumerates only maximal jump sequences; the AI picks among
//! those, so it never stops a multi-jump early. Ties are broken by
//! turn order (first maximum wins), which is deterministic.

use crate::game::{CheckersGame, Color, Turn};

/// Pick `player`'s turn greedily: the legal turn leaving the best
/// evaluated position for `player`. Returns `None` when `player`
/// has no legal turn (no pieces, blocked, or the game is over).
/// The caller must pass the player to move; if `player` is not
/// `current_player` the result is still computed from `player`'s
/// point of view on a clone whose turn was set to `player` — but
/// normally front-ends call this only on the side to move.
pub fn best_turn(game: &CheckersGame, player: Color) -> Option<Turn> {
    if game.is_game_over() {
        return None;
    }
    let mut probe = game.clone();
    if probe.current_player != player {
        probe.current_player = player;
    }
    probe
        .legal_turns()
        .into_iter()
        .max_by_key(|turn| score_after(&probe, turn, player))
}

/// Score the position after `player` plays `turn` (assumed legal).
/// Higher is better for `player`.
fn score_after(game: &CheckersGame, turn: &Turn, player: Color) -> i32 {
    let mut simulated = game.clone();
    if simulated.make_turn(turn).is_err() {
        return i32::MIN;
    }
    evaluate(&simulated, player)
}

/// Static evaluation from `player`'s point of view: material first
/// (king = 3, man = 1), then advancement (men and kings are rewarded
/// for sitting closer to the opponent's crown row, which also
/// discourages aimless king shuffling), and a small mobility term.
fn evaluate(game: &CheckersGame, player: Color) -> i32 {
    let opponent = player.opponent();
    let material = |color: Color| -> i32 {
        let men = (game.piece_count(color) - game.king_count(color)) as i32;
        let kings = game.king_count(color) as i32;
        men + 3 * kings
    };
    let mut score = (material(player) - material(opponent)) * 10;

    score += advancement(game, player);
    score -= advancement(game, opponent);
    score += mobility(game, player) - mobility(game, opponent);
    if game.is_game_over() {
        match game.winner() {
            Some(winner) if winner == player => score += 1000,
            Some(_) => score -= 1000,
            None => {}
        }
    }
    score
}

/// Sum over `player`'s pieces of progress toward the crown row:
/// a man earns one point per rank advanced; a king earns a smaller
/// per-rank bonus so pushing a king forward is mildly preferred
/// over shuttling it backward (which would lose the bonus).
fn advancement(game: &CheckersGame, player: Color) -> i32 {
    let crown_rank = match player {
        Color::Light => 0i32,
        Color::Dark => 7,
    };
    let mut total = 0;
    for file in 0..crate::game::BOARD_SIZE {
        for rank in 0..crate::game::BOARD_SIZE {
            match game.piece_at((file, rank)) {
                Some(crate::game::Piece::Man(color)) if color == player => {
                    total += (crown_rank - rank as i32).abs();
                }
                Some(crate::game::Piece::King(color)) if color == player => {
                    total += (crown_rank - rank as i32).abs() / 2;
                }
                _ => {}
            }
        }
    }
    total
}

/// Number of complete legal turns `color` would have on this board
/// (computed on a clone with the turn set to `color`; 0 once the
/// game is over).
fn mobility(game: &CheckersGame, color: Color) -> i32 {
    if game.is_game_over() || game.must_jump_again() && game.current_player != color {
        return 0;
    }
    let mut probe = game.clone();
    probe.current_player = color;
    // legal_turns is empty mid-multi-jump; that case does not arise
    // for fully played turns, which is all `evaluate` scores.
    probe.legal_turns().len() as i32
}
