use crate::ai::Ai;
use crate::game::{Board, Cell, GameState, Player};

/// An empty board (all cells `Cell::Empty`, Black to move, still
/// `GameState::Playing`) for hand-built positions.
fn cleared_board() -> Board {
    let mut board = Board::new();
    board.grid = [[Cell::Empty; 8]; 8];
    board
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
fn test_default_matches_new() {
    let board = Board::default();
    assert_eq!(board.current_player, Player::Black);
    assert_eq!(board.state, GameState::Playing);
    assert_eq!(board.count_pieces(), (2, 2));
}

#[test]
fn test_opponent() {
    assert_eq!(Player::Black.opponent(), Player::White);
    assert_eq!(Player::White.opponent(), Player::Black);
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
fn test_valid_moves_white_start() {
    let board = Board::new();
    let valid_moves = board.get_valid_moves(Player::White);
    // White's opening moves mirror Black's across the center 2x2.
    assert_eq!(valid_moves.len(), 4);
    assert!(valid_moves.contains(&(2, 4)));
    assert!(valid_moves.contains(&(3, 5)));
    assert!(valid_moves.contains(&(4, 2)));
    assert!(valid_moves.contains(&(5, 3)));
}

#[test]
fn test_valid_moves_empty_when_game_over() {
    let mut board = Board::new();
    board.state = GameState::GameOver { winner: None };
    assert!(board.get_valid_moves(Player::Black).is_empty());
    assert!(board.get_valid_moves(Player::White).is_empty());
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
fn test_make_move_rejects_occupied_cell() {
    let mut board = Board::new();
    assert!(!board.make_move(3, 3), "occupied cells are not playable");
    assert_eq!(board.current_player, Player::Black);
    assert_eq!(board.count_pieces(), (2, 2), "board must be unchanged");
}

#[test]
fn test_make_move_rejects_without_flips() {
    let mut board = Board::new();
    // A corner move on the opening board brackets nothing.
    assert!(!board.make_move(0, 0));
    assert_eq!(board.current_player, Player::Black);
    assert_eq!(board.count_pieces(), (2, 2), "board must be unchanged");
}

#[test]
fn test_make_move_rejected_when_game_over() {
    let mut board = Board::new();
    board.state = GameState::GameOver {
        winner: Some(Player::Black),
    };
    // (2, 3) would be legal mid-game but the game is already over.
    assert!(!board.make_move(2, 3));
}

#[test]
fn test_flipped_pieces_occupied_cell_returns_empty() {
    let board = Board::new();
    assert!(board.get_flipped_pieces(3, 3, Player::Black).is_empty());
}

#[test]
fn test_flipped_pieces_requires_own_bracket() {
    let mut board = cleared_board();
    board.grid[0][1] = Cell::Piece(Player::White);
    // A lone opponent piece runs into empty space, not a bracket.
    assert!(board.get_flipped_pieces(0, 0, Player::Black).is_empty());

    // Opponent pieces running off the board edge also never flip.
    board.grid[0][2] = Cell::Piece(Player::White);
    assert!(board.get_flipped_pieces(0, 0, Player::Black).is_empty());
}

#[test]
fn test_flipped_pieces_for_white() {
    let mut board = cleared_board();
    board.grid[0][1] = Cell::Piece(Player::Black);
    board.grid[0][2] = Cell::Piece(Player::White);
    assert_eq!(
        board.get_flipped_pieces(0, 0, Player::White),
        vec![(0, 1)]
    );
    assert!(board.get_flipped_pieces(0, 0, Player::Black).is_empty());
}

#[test]
fn test_flipped_pieces_multiple_directions() {
    let mut board = cleared_board();
    board.grid[1][0] = Cell::Piece(Player::White);
    board.grid[2][0] = Cell::Piece(Player::Black);
    board.grid[1][1] = Cell::Piece(Player::White);
    board.grid[2][2] = Cell::Piece(Player::Black);

    let flipped = board.get_flipped_pieces(0, 0, Player::Black);
    assert_eq!(flipped.len(), 2, "column and diagonal both flip");
    assert!(flipped.contains(&(1, 0)));
    assert!(flipped.contains(&(1, 1)));
}

#[test]
fn test_make_move_flips_multiple_directions() {
    let mut board = cleared_board();
    board.grid[1][0] = Cell::Piece(Player::White);
    board.grid[2][0] = Cell::Piece(Player::Black);
    board.grid[1][1] = Cell::Piece(Player::White);
    board.grid[2][2] = Cell::Piece(Player::Black);

    assert!(board.make_move(0, 0));
    assert_eq!(board.grid[0][0], Cell::Piece(Player::Black));
    assert_eq!(board.grid[1][0], Cell::Piece(Player::Black));
    assert_eq!(board.grid[1][1], Cell::Piece(Player::Black));
}

#[test]
fn test_make_move_does_not_flip_beyond_bracket() {
    let mut board = cleared_board();
    board.grid[0][1] = Cell::Piece(Player::White);
    board.grid[0][2] = Cell::Piece(Player::Black);
    board.grid[0][3] = Cell::Piece(Player::White);

    assert!(board.make_move(0, 0));
    assert_eq!(board.grid[0][1], Cell::Piece(Player::Black));
    // The White piece past the bracket stays White.
    assert_eq!(board.grid[0][3], Cell::Piece(Player::White));
}

#[test]
fn test_count_pieces() {
    let mut board = Board::new();
    assert_eq!(board.count_pieces(), (2, 2));
    assert!(board.make_move(2, 3));
    // Black placed one and flipped one: 4 black, 1 white.
    assert_eq!(board.count_pieces(), (4, 1));
}

#[test]
fn test_pass_when_opponent_has_no_moves() {
    let mut board = cleared_board();
    // Black can play (0,0) flipping (0,1). White then has no moves
    // (the only White cell (0,3) brackets nothing) while Black can
    // still play (0,4), so the turn stays with Black.
    board.grid[0][1] = Cell::Piece(Player::White);
    board.grid[0][2] = Cell::Piece(Player::Black);
    board.grid[0][3] = Cell::Piece(Player::White);

    assert!(board.make_move(0, 0));
    assert_eq!(board.state, GameState::Playing);
    assert_eq!(
        board.current_player,
        Player::Black,
        "White must pass: turn stays with Black"
    );
}

#[test]
fn test_game_over_detects_winner() {
    let mut board = cleared_board();
    // Fill the board Black, leaving a White pair Black can flip
    // into the last empty corner for a 64-0 finish.
    board.grid = [[Cell::Piece(Player::Black); 8]; 8];
    board.grid[7][5] = Cell::Piece(Player::White);
    board.grid[7][6] = Cell::Piece(Player::White);
    board.grid[7][7] = Cell::Empty;

    assert!(board.make_move(7, 7));
    assert_eq!(
        board.state,
        GameState::GameOver {
            winner: Some(Player::Black)
        }
    );
    assert_eq!(board.count_pieces(), (64, 0));
}

#[test]
fn test_game_over_draw() {
    let mut board = cleared_board();
    // After Black plays (0,0) the count is 3-3 and neither side has
    // a move left: the distant White trio brackets nothing.
    board.grid[0][1] = Cell::Piece(Player::White);
    board.grid[0][2] = Cell::Piece(Player::Black);
    board.grid[7][5] = Cell::Piece(Player::White);
    board.grid[7][6] = Cell::Piece(Player::White);
    board.grid[7][7] = Cell::Piece(Player::White);

    assert!(board.make_move(0, 0));
    assert_eq!(board.count_pieces(), (3, 3));
    assert_eq!(board.state, GameState::GameOver { winner: None });
}

#[test]
fn test_ai_returns_valid_move() {
    let board = Board::new();
    let mv = Ai::get_best_move(&board, Player::Black);
    assert!(mv.is_some());
    if let Some((r, c)) = mv {
        assert!(board.get_valid_moves(Player::Black).contains(&(r, c)));
    }
}

#[test]
fn test_ai_picks_move_with_most_flips() {
    let mut board = cleared_board();
    // (0,0) flips two Whites along the top row; (7,4) flips only one.
    board.grid[0][1] = Cell::Piece(Player::White);
    board.grid[0][2] = Cell::Piece(Player::White);
    board.grid[0][3] = Cell::Piece(Player::Black);
    board.grid[7][5] = Cell::Piece(Player::White);
    board.grid[7][6] = Cell::Piece(Player::Black);

    assert_eq!(
        Ai::get_best_move(&board, Player::Black),
        Some((0, 0)),
        "the two-flip move beats the one-flip move"
    );
}

#[test]
fn test_ai_returns_none_when_no_moves() {
    let mut board = cleared_board();
    board.grid = [[Cell::Piece(Player::Black); 8]; 8];
    assert_eq!(Ai::get_best_move(&board, Player::White), None);
}

/// A full greedy-AI-vs-itself game must terminate at GameOver; while
/// the game is playing the side to move always has at least one move.
#[test]
fn test_full_ai_game_reaches_game_over() {
    let mut board = Board::new();
    let mut guard = 0;
    while board.state == GameState::Playing && guard < 200 {
        let player = board.current_player;
        match Ai::get_best_move(&board, player) {
            Some((r, c)) => {
                assert!(board.make_move(r, c));
            }
            None => break,
        }
        guard += 1;
    }

    assert!(
        matches!(board.state, GameState::GameOver { .. }),
        "game did not reach the game over state"
    );
    let (black, white) = board.count_pieces();
    assert!(black + white <= 64);
    assert!(guard > 0, "at least one move was played");
}
