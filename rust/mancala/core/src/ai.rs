//! A simple greedy AI for Mancala.
//!
//! [`best_move`] simulates every legal move on a clone of the game
//! and scores the resulting position from the mover's point of view:
//! store difference dominates, with small bonuses for keeping the
//! turn (free move) and for capturing. It is a one-ply baseline for
//! watching a game play itself and for tests, not a solver — like
//! the one-ply player in `rust/othello`.

use crate::game::{MancalaGame, Player};

/// Pick `player`'s move greedily: the legal move leaving the best
/// `(my store) - (their store)` after the move (ties broken towards
/// captures and free turns). Returns `None` when `player` has no
/// legal move (empty side, or the game is over).
pub fn best_move(game: &MancalaGame, player: Player) -> Option<usize> {
    game.legal_moves(player)
        .into_iter()
        .max_by_key(|&pit| score_after(game, pit, player))
}

/// Score the position after `player` sows `pit` (assumed legal).
/// Higher is better for `player`.
fn score_after(game: &MancalaGame, pit: usize, player: Player) -> i32 {
    let mut simulated = game.clone();
    // The simulation must be `player`'s move; legal moves were listed
    // for `player`, so this only fails if the caller broke the rules.
    if simulated.current_player != player {
        simulated.current_player = player;
    }
    let outcome = match simulated.make_move(pit) {
        Ok(outcome) => outcome,
        Err(_) => return i32::MIN,
    };

    let opponent = player.opponent();
    let store_diff =
        i32::from(simulated.store_seeds(player)) - i32::from(simulated.store_seeds(opponent));
    let mut score = store_diff * 10;
    if outcome.extra_turn {
        score += 5;
    }
    score += i32::from(outcome.captured);
    score
}
