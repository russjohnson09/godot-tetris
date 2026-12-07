pub struct Ai {
    // Basic AI implementation
}

impl Ai {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get_best_move(board: &crate::game::Board, player: crate::game::Player) -> Option<(usize, usize)> {
        let valid_moves = board.get_valid_moves(player);
        if valid_moves.is_empty() {
            return None;
        }
        // Simple heuristic: pick the move that flips the most pieces, or just first/random.
        // Let's pick the one that maximizes flipped pieces.
        let mut best_move = valid_moves[0];
        let mut max_flipped = 0;

        for &m in &valid_moves {
            let flipped = board.get_flipped_pieces(m.0, m.1, player);
            if flipped.len() > max_flipped {
                max_flipped = flipped.len();
                best_move = m;
            }
        }
        Some(best_move)
    }
}
