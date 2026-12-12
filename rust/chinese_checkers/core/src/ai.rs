//! Greedy one-ply AI: plays the complete turn (step or jump
//! chain) whose resulting position scores best for the mover —
//! pieces in the target point count most, then progress toward
//! it. Deliberately simple (like the AIs in `rust/checkers`,
//! `rust/chess` and `rust/scrabble`): no opponent modelling, no
//! blocking play. Returns `None` when no turn exists (the caller
//! should pass, if passing is legal).

use crate::board::Cube;
use crate::game::{ChineseCheckersGame, GameStatus};

pub fn best_turn(game: &ChineseCheckersGame, player: usize) -> Option<crate::game::Turn> {
    if game.is_game_over() || game.current_player != player {
        return None;
    }
    let mut best: Option<(crate::game::Turn, i32)> = None;
    for turn in game.legal_turns() {
        let mut next = game.clone();
        if next.make_turn(&turn).is_err() {
            continue;
        }
        let score = evaluate(&next, player);
        if best.as_ref().is_none_or(|(_, s)| score > *s) {
            best = Some((turn, score));
        }
    }
    best.map(|(turn, _)| turn)
}

/// Position score from `player`'s perspective: own progress minus
/// every opponent's progress. Progress rewards pieces seated in a
/// player's target point, then closeness to it.
fn evaluate(game: &ChineseCheckersGame, player: usize) -> i32 {
    match game.status() {
        GameStatus::Won(winner) => {
            return if winner == player {
                1_000_000
            } else {
                -1_000_000
            };
        }
        GameStatus::Draw => return 0,
        GameStatus::Playing => {}
    }
    let mut score = 0;
    for p in 0..game.player_count() {
        let target_cells = game.player_target(p).cells();
        let mut p_score = 0;
        for piece in game.pieces_of(p) {
            if target_cells.contains(&piece) {
                p_score += 500;
            }
            let nearest = target_cells
                .iter()
                .map(|&cell| piece.distance(cell))
                .min()
                .unwrap_or(0) as i32;
            p_score -= nearest * 10;
        }
        // Advance bonus: pieces that have left the home point at
        // all (a cheap proxy for development, only weakly used).
        let home_cells = game.player_home(p).cells();
        let advanced = game
            .pieces_of(p)
            .iter()
            .filter(|piece| !home_cells.contains(piece))
            .count() as i32;
        p_score += advanced * 2;
        if p == player {
            score += p_score;
        } else {
            score -= p_score;
        }
    }
    score
}

/// Minimum cube distance from `piece` to any of `player`'s target
/// holes (0 when already in the target point).
pub fn distance_to_target(game: &ChineseCheckersGame, player: usize, piece: Cube) -> u32 {
    game.player_target(player)
        .cells()
        .iter()
        .map(|&cell| piece.distance(cell))
        .min()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Corner;
    use crate::game::ChineseCheckersGame;

    #[test]
    fn ai_finds_an_opening_turn() {
        let game = ChineseCheckersGame::new();
        let turn = best_turn(&game, 0).expect("opening turn exists");
        let mut game = game;
        game.make_turn(&turn).unwrap();
        assert_eq!(game.current_player, 1);
    }

    #[test]
    fn ai_takes_the_winning_move_into_the_target() {
        // Player 0 (bottom/ZMinus home, target ZPlus top) occupies
        // nine of the ten target holes; the empty one is the base
        // hole (-1,-4,5), and its tenth piece at (0,-4,4) steps in.
        // (The tip hole cannot be the winning landing: every hole
        // that can step/jump into it is itself a target hole.)
        let mut pieces: Vec<(Cube, usize)> = Corner::ZPlus
            .cells()
            .into_iter()
            .filter(|c| *c != Cube::new(-1, -4, 5))
            .map(|c| (c, 0))
            .collect();
        pieces.push((Cube::new(0, -4, 4), 0));
        let mut seen: std::collections::HashSet<Cube> =
            pieces.iter().map(|&(hole, _)| hole).collect();
        for cell in Corner::ZMinus.cells().into_iter().take(9) {
            if seen.insert(cell) {
                pieces.push((cell, 1));
            }
        }
        let game = ChineseCheckersGame::from_position(&pieces, &[Corner::ZMinus, Corner::ZPlus], 0);
        let turn = best_turn(&game, 0).expect("a turn exists");
        let mut next = game.clone();
        next.make_turn(&turn).unwrap();
        assert_eq!(
            next.winner(),
            Some(0),
            "AI should complete the target point: {turn:?}"
        );
    }

    #[test]
    fn ai_returns_none_for_wrong_player() {
        let game = ChineseCheckersGame::new();
        assert!(best_turn(&game, 1).is_none());
        assert!(best_turn(&game, 0).is_some());
    }
}
