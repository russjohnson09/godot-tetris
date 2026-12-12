//! Two-ply negamax AI (material + checkmate scores).
//!
//! Deliberately modest — like the AIs in `rust/checkers` and
//! `rust/scrabble` it is a baseline opponent for human play,
//! AI-vs-AI demos and tests, not a chess engine. Depth 2 (own move
//! plus opponent reply) with material evaluation from the mover's
//! perspective picks up free pieces and avoids hanging them;
//! checkmate in one is always taken. Returns `None` when the game
//! is over or it is not `player`'s turn.

use crate::{ChessGame, Color, GameStatus, Move};

const MATE_SCORE: i32 = 1_000_000;

pub fn best_move(game: &ChessGame, player: Color) -> Option<Move> {
    if game.is_game_over() || game.current_player != player {
        return None;
    }
    let mut best: Option<(Move, i32)> = None;
    for mv in game.legal_moves() {
        let mut next = game.clone();
        next.make_move(mv).ok()?;
        let score = -search(&next, 1);
        if best.as_ref().is_none_or(|(_, s)| score > *s) {
            best = Some((mv, score));
        }
    }
    best.map(|(mv, _)| mv)
}

/// Negamax value for the side to move; `depth` plies remain.
fn search(game: &ChessGame, depth: u32) -> i32 {
    match game.status() {
        GameStatus::Checkmate(_) => return -MATE_SCORE,
        GameStatus::Stalemate | GameStatus::Draw(_) => return 0,
        GameStatus::Playing => {}
    }
    let mover = game.current_player;
    if depth == 0 {
        return game.material_balance(mover);
    }
    let mut best = i32::MIN;
    for mv in game.legal_moves() {
        let mut next = game.clone();
        if next.make_move(mv).is_err() {
            continue;
        }
        best = best.max(-search(&next, depth - 1));
    }
    if best == i32::MIN {
        best = game.material_balance(mover);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ChessGame, Color, PieceKind};

    #[test]
    fn ai_takes_free_piece() {
        // White pawn on d5 can capture a hanging black queen on e6.
        let game = ChessGame::from_position(
            &[
                (4, 7, PieceKind::King, Color::White),
                (4, 0, PieceKind::King, Color::Black),
                (3, 3, PieceKind::Pawn, Color::White),
                (4, 2, PieceKind::Queen, Color::Black),
            ],
            Color::White,
        );
        let mv = best_move(&game, Color::White).expect("a move exists");
        assert_eq!(mv.to, (4, 2));
        assert_eq!(mv.from, (3, 3));
    }

    #[test]
    fn ai_delivers_checkmate_in_one() {
        // Fool's-mate pattern: ...Qh4#. White to move that mates:
        // black queen on d8 (3,0), pawn f7 is (5,1)... construct the
        // classic: White Qh5, black pawn f7 weak. Simpler back-rank:
        // White rook a1 can deliver Ra8# against Kg8 + pawns f7,g7,h7?
        // Use Qxf7 pattern-free: White queen d1->h5, pawns e5/g5...
        // Back-rank mate: rook on a-file to a8.
        let game = ChessGame::from_position(
            &[
                (6, 0, PieceKind::King, Color::Black),
                (5, 1, PieceKind::Pawn, Color::Black),
                (6, 1, PieceKind::Pawn, Color::Black),
                (7, 1, PieceKind::Pawn, Color::Black),
                (4, 7, PieceKind::King, Color::White),
                (0, 7, PieceKind::Rook, Color::White),
            ],
            Color::White,
        );
        let mv = best_move(&game, Color::White).expect("mate exists");
        assert_eq!(mv.to, (0, 0));
    }

    #[test]
    fn ai_returns_none_when_not_its_turn() {
        let game = ChessGame::new();
        assert!(best_move(&game, Color::Black).is_none());
        assert!(best_move(&game, Color::White).is_some());
    }
}
