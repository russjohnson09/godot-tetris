use crate::ai::Ai;
use crate::game::{Board, Cell, GameState, Player};

fn board_with_grid(grid: [[Cell; 8]; 8], player: Player) -> Board {
    Board {
        grid,
        current_player: player,
        state: GameState::Playing,
    }
}

fn filled_grid(cell: Cell) -> [[Cell; 8]; 8] {
    [[cell; 8]; 8]
}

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

#[test]
fn test_count_pieces() {
    let board = Board::new();
    assert_eq!(board.count_pieces(), (2, 2));

    let mut board = Board::new();
    assert!(board.make_move(2, 3));
    // Black placed one piece and flipped one white piece.
    assert_eq!(board.count_pieces(), (4, 1));
}

#[test]
fn test_invalid_moves_rejected() {
    let mut board = Board::new();

    // Occupied cell.
    assert!(!board.make_move(3, 3));
    // Empty cell that flips nothing.
    assert!(!board.make_move(0, 0));

    assert_eq!(board.current_player, Player::Black);
    assert_eq!(board.state, GameState::Playing);
    assert_eq!(board.count_pieces(), (2, 2));
}

#[test]
fn test_flipped_pieces_multiple_directions() {
    let mut grid = filled_grid(Cell::Empty);
    grid[4][5] = Cell::Piece(Player::White);
    grid[4][6] = Cell::Piece(Player::Black);
    grid[5][4] = Cell::Piece(Player::White);
    grid[6][4] = Cell::Piece(Player::Black);
    grid[5][5] = Cell::Piece(Player::White);
    grid[6][6] = Cell::Piece(Player::Black);

    let board = board_with_grid(grid, Player::Black);

    // (4,4) is empty; playing there brackets white pieces to the right,
    // below, and diagonally down-right -- three separate flip lines.
    let flipped = board.get_flipped_pieces(4, 4, Player::Black);
    assert_eq!(flipped.len(), 3);
    assert!(flipped.contains(&(4, 5)));
    assert!(flipped.contains(&(5, 4)));
    assert!(flipped.contains(&(5, 5)));
}

#[test]
fn test_flipped_pieces_requires_bracket() {
    let mut grid = filled_grid(Cell::Empty);
    // White pieces with no black piece beyond them flip nothing.
    grid[4][5] = Cell::Piece(Player::White);
    grid[5][4] = Cell::Piece(Player::White);

    let board = board_with_grid(grid, Player::Black);
    assert!(board.get_flipped_pieces(4, 4, Player::Black).is_empty());
}

#[test]
fn test_pass_when_opponent_has_no_moves() {
    // Nearly full board: Black to move plays (7,6), flipping (7,5).
    // White then has no legal move while Black still does at (5,4),
    // so the turn stays with Black. The empty (5,6) keeps White's
    // (7,7) diagonal broken: (6,6) is white but (5,6) is empty, so the
    // ray neither flips nor reaches a black terminator.
    let mut grid = filled_grid(Cell::Piece(Player::Black));
    grid[5][4] = Cell::Empty;
    grid[5][5] = Cell::Piece(Player::White);
    grid[5][6] = Cell::Empty;
    grid[6][5] = Cell::Piece(Player::White);
    grid[6][6] = Cell::Piece(Player::White);
    grid[7][5] = Cell::Piece(Player::White);
    grid[7][6] = Cell::Empty;
    grid[7][7] = Cell::Empty;

    let mut board = board_with_grid(grid, Player::Black);
    assert!(board.get_valid_moves(Player::Black).contains(&(7, 6)));

    assert!(board.make_move(7, 6));
    assert_eq!(board.grid[7][5], Cell::Piece(Player::Black));
    assert!(board.get_valid_moves(Player::White).is_empty());
    assert_eq!(board.current_player, Player::Black);
}

#[test]
fn test_game_over_with_winner() {
    // One empty cell remains; Black fills it, flipping the last white
    // piece, leaving a board of all black.
    let mut grid = filled_grid(Cell::Piece(Player::Black));
    grid[7][4] = Cell::Piece(Player::White);
    grid[7][5] = Cell::Empty;

    let mut board = board_with_grid(grid, Player::Black);
    assert!(board.make_move(7, 5));

    assert_eq!(
        board.state,
        GameState::GameOver {
            winner: Some(Player::Black)
        }
    );
    assert_eq!(board.count_pieces(), (64, 0));
    assert!(board.get_valid_moves(Player::Black).is_empty());
    assert!(board.get_valid_moves(Player::White).is_empty());
}

#[test]
fn test_game_over_draw() {
    // 30 black, 33 white, one empty. Black plays the last cell flipping
    // exactly one white piece, leaving 32/32.
    let mut grid = filled_grid(Cell::Piece(Player::Black));
    // Rows 0-3 give 32 extra white pieces; (7,4) is the flippable one.
    for row in grid.iter_mut().take(4) {
        row.fill(Cell::Piece(Player::White));
    }
    grid[7][4] = Cell::Piece(Player::White);
    grid[7][5] = Cell::Empty;

    let mut board = board_with_grid(grid, Player::Black);
    assert_eq!(board.count_pieces(), (30, 33));

    assert!(board.make_move(7, 5));
    assert_eq!(
        board.state,
        GameState::GameOver { winner: None }
    );
    assert_eq!(board.count_pieces(), (32, 32));
}

#[test]
fn test_ai_returns_none_without_moves() {
    let grid = filled_grid(Cell::Piece(Player::Black));
    let board = board_with_grid(grid, Player::Black);
    assert_eq!(Ai::get_best_move(&board, Player::Black), None);
}

#[test]
fn test_ai_prefers_move_flipping_most_pieces() {
    let mut grid = filled_grid(Cell::Empty);
    // Move at (4,0) flips one piece; move at (4,3) flips two.
    grid[4][1] = Cell::Piece(Player::White);
    grid[4][2] = Cell::Piece(Player::Black);
    grid[4][4] = Cell::Piece(Player::White);
    grid[4][5] = Cell::Piece(Player::White);
    grid[4][6] = Cell::Piece(Player::Black);

    let board = board_with_grid(grid, Player::Black);
    assert_eq!(Ai::get_best_move(&board, Player::Black), Some((4, 3)));
}
