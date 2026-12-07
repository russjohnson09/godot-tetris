#[cfg(test)]
mod tests {
    use crate::game::{Board, Cell, GameState, Player};

    #[test]
    fn test_initial_board() {
        let board = Board::new();
        assert_eq!(board.current_player, Player::Black);
        assert_eq!(board.state, GameState::Playing);

        // Check central 2x2
        assert_eq!(board.grid[3][3], Cell::Piece(Player::White));
        assert_eq!(board.grid[4][3], Cell::Piece(Player::Black));
        assert_eq!(board.grid[3][4], Cell::Piece(Player::Black));
        assert_eq!(board.grid[4][4], Cell::Piece(Player::White));
    }

    #[test]
    fn test_valid_moves_start() {
        let board = Board::new();
        let valid_moves = board.get_valid_moves(Player::Black);
        // At start, Black has 4 valid moves
        assert_eq!(valid_moves.len(), 4);
        assert!(valid_moves.contains(&(2, 3)));
        assert!(valid_moves.contains(&(3, 2)));
        assert!(valid_moves.contains(&(4, 5)));
        assert!(valid_moves.contains(&(5, 4)));
    }

    #[test]
    fn test_make_move_flips() {
        let mut board = Board::new();
        // Play Black at (2, 3)
        assert!(board.make_move(2, 3));
        // (3, 3) was White, should now be flipped to Black
        assert_eq!(board.grid[2][3], Cell::Piece(Player::Black));
        assert_eq!(board.grid[3][3], Cell::Piece(Player::Black));
        // Turn should advance to White
        assert_eq!(board.current_player, Player::White);
    }
}
