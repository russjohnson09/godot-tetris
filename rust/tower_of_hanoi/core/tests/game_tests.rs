//! Integration tests for Tower of Hanoi core rules.

use tower_of_hanoi_core::{GameState, HanoiGame, MoveError};

#[test]
fn initial_position_has_all_disks_on_first_peg() {
    let game = HanoiGame::new(4);
    assert_eq!(game.pegs[0], vec![4, 3, 2, 1]);
    assert!(game.pegs[1].is_empty());
    assert!(game.pegs[2].is_empty());
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.moves_made, 0);
}

#[test]
fn valid_move_moves_top_disk() {
    let mut game = HanoiGame::new(3);
    // Move disk 1 from peg 0 to peg 2
    assert!(game.make_move(0, 2).is_ok());
    assert_eq!(game.pegs[0], vec![3, 2]);
    assert_eq!(game.pegs[2], vec![1]);
    assert_eq!(game.moves_made, 1);
}

#[test]
fn cannot_move_from_empty_peg() {
    let mut game = HanoiGame::new(3);
    let result = game.make_move(1, 2);
    assert_eq!(result, Err(MoveError::EmptySource));
    assert_eq!(game.moves_made, 0);
}

#[test]
fn cannot_place_larger_on_smaller() {
    let mut game = HanoiGame::new(3);
    // Move disk 1 to peg 2
    game.make_move(0, 2).unwrap();
    // Try to move disk 2 onto disk 1 - should fail
    let result = game.make_move(0, 2);
    assert_eq!(result, Err(MoveError::LargerOnSmaller));
    // State should be unchanged
    assert_eq!(game.pegs[0], vec![3, 2]);
    assert_eq!(game.pegs[2], vec![1]);
}

#[test]
fn cannot_move_to_same_peg() {
    let mut game = HanoiGame::new(3);
    let result = game.make_move(0, 0);
    assert_eq!(result, Err(MoveError::SamePeg));
}

#[test]
fn invalid_peg_index_rejected() {
    let mut game = HanoiGame::new(3);
    assert_eq!(game.make_move(0, 3), Err(MoveError::InvalidPeg));
    assert_eq!(game.make_move(3, 0), Err(MoveError::InvalidPeg));
    assert_eq!(game.make_move(99, 0), Err(MoveError::InvalidPeg));
}

#[test]
fn undo_restores_previous_state() {
    let mut game = HanoiGame::new(3);
    game.make_move(0, 2).unwrap();
    game.make_move(0, 1).unwrap();
    assert_eq!(game.moves_made, 2);

    assert!(game.undo());
    assert_eq!(game.pegs[0], vec![3, 2]);
    assert_eq!(game.pegs[1], Vec::<u8>::new());
    assert_eq!(game.moves_made, 1);

    assert!(game.undo());
    assert_eq!(game.pegs[0], vec![3, 2, 1]);
    assert_eq!(game.moves_made, 0);

    // No more history
    assert!(!game.undo());
}

#[test]
fn solving_one_disk() {
    let mut game = HanoiGame::new(1);
    game.make_move(0, 2).unwrap();
    assert_eq!(game.state, GameState::Solved);
    assert!(game.is_solved());
}

#[test]
fn solving_two_disks_optimally() {
    let mut game = HanoiGame::new(2);
    // Optimal solution for 2 disks: 3 moves
    // 1: disk1 0->1, 2: disk2 0->2, 3: disk1 1->2
    game.make_move(0, 1).unwrap(); // disk 1 to peg 1
    game.make_move(0, 2).unwrap(); // disk 2 to peg 2
    game.make_move(1, 2).unwrap(); // disk 1 to peg 2
    assert_eq!(game.state, GameState::Solved);
    assert_eq!(game.moves_made, 3);
    assert_eq!(game.moves_made, game.optimal_moves());
}

#[test]
fn solving_three_disks_optimally() {
    let mut game = HanoiGame::new(3);
    // Optimal solution for 3 disks: 7 moves
    game.make_move(0, 2).unwrap(); // 1
    game.make_move(0, 1).unwrap(); // 2
    game.make_move(2, 1).unwrap(); // 1
    game.make_move(0, 2).unwrap(); // 3
    game.make_move(1, 0).unwrap(); // 1
    game.make_move(1, 2).unwrap(); // 2
    game.make_move(0, 2).unwrap(); // 1
    assert_eq!(game.state, GameState::Solved);
    assert_eq!(game.moves_made, 7);
}

#[test]
fn cannot_move_after_solved() {
    let mut game = HanoiGame::new(1);
    game.make_move(0, 2).unwrap();
    assert_eq!(game.state, GameState::Solved);
    // Trying to move after solved should fail (returns SamePeg as generic error)
    let result = game.make_move(2, 0);
    assert!(result.is_err());
}

#[test]
fn select_peg_and_move() {
    let mut game = HanoiGame::new(3);
    // Select peg 0
    let result = game.select_peg(0);
    assert!(result.is_none());
    assert_eq!(game.selected_peg, Some(0));

    // Select peg 2 - should move disk
    let result = game.select_peg(2);
    assert!(matches!(result, Some(Ok(()))));
    assert_eq!(game.selected_peg, None);
    assert_eq!(game.pegs[2], vec![1]);
    assert_eq!(game.moves_made, 1);
}

#[test]
fn select_same_peg_deselects() {
    let mut game = HanoiGame::new(3);
    game.select_peg(0);
    assert_eq!(game.selected_peg, Some(0));
    game.select_peg(0);
    assert_eq!(game.selected_peg, None);
    assert_eq!(game.moves_made, 0);
}

#[test]
fn select_empty_peg_does_nothing() {
    let mut game = HanoiGame::new(3);
    let result = game.select_peg(1);
    assert!(result.is_none());
    assert_eq!(game.selected_peg, None);
}

#[test]
fn is_valid_move_checks() {
    let mut game = HanoiGame::new(3);
    // Can move disk 1 from peg 0 to empty peg 1 or 2
    assert!(game.is_valid_move(0, 1));
    assert!(game.is_valid_move(0, 2));
    // Cannot move from empty peg
    assert!(!game.is_valid_move(1, 0));
    // Cannot move to same peg
    assert!(!game.is_valid_move(0, 0));

    // Move disk 1 to peg 2
    game.make_move(0, 2).unwrap();
    // Now disk 2 (top of peg 0) cannot go on disk 1 (peg 2)
    assert!(!game.is_valid_move(0, 2));
    // But disk 1 can go back to peg 0 (on top of disk 2)
    assert!(game.is_valid_move(2, 0));
}

#[test]
fn from_pegs_custom_position() {
    let pegs = [vec![3, 2], vec![1], vec![]];
    let game = HanoiGame::from_pegs(pegs);
    assert_eq!(game.num_disks, 3);
    assert_eq!(game.state, GameState::Playing);
}

#[test]
fn from_pegs_solved_position() {
    let pegs = [vec![], vec![], vec![3, 2, 1]];
    let game = HanoiGame::from_pegs(pegs);
    assert_eq!(game.state, GameState::Solved);
}

#[test]
fn larger_disk_count() {
    let game = HanoiGame::new(5);
    assert_eq!(game.pegs[0], vec![5, 4, 3, 2, 1]);
    assert_eq!(game.optimal_moves(), 31);
}

#[test]
fn move_error_display_messages() {
    assert_eq!(MoveError::EmptySource.to_string(), "Source peg is empty");
    assert_eq!(
        MoveError::LargerOnSmaller.to_string(),
        "Cannot place a larger disk on a smaller disk"
    );
    assert_eq!(
        MoveError::SamePeg.to_string(),
        "Source and destination are the same peg"
    );
    assert_eq!(MoveError::InvalidPeg.to_string(), "Invalid peg index");
}

#[test]
fn game_display_shows_pegs_and_counts() {
    let mut game = HanoiGame::new(2);
    game.make_move(0, 1).unwrap();
    let text = game.to_string();
    assert!(text.contains("Tower of Hanoi (2 disks, 1 moves):"));
    assert!(text.contains("Left  : [2]"));
    assert!(text.contains("Middle: [1]"));
    assert!(text.contains("Right : []"));
}

#[test]
fn select_peg_out_of_range_returns_error() {
    let mut game = HanoiGame::new(3);
    assert_eq!(game.select_peg(3), Some(Err(MoveError::InvalidPeg)));
    assert_eq!(game.select_peg(99), Some(Err(MoveError::InvalidPeg)));
    assert_eq!(game.selected_peg, None);
}

#[test]
fn select_peg_failed_move_clears_selection() {
    let mut game = HanoiGame::new(2);
    game.make_move(0, 2).unwrap(); // disk 1 rests on peg 2

    game.select_peg(0); // disk 2 is on top of peg 0
    let result = game.select_peg(2); // disk 2 onto disk 1 is illegal
    assert_eq!(result, Some(Err(MoveError::LargerOnSmaller)));
    assert_eq!(game.selected_peg, None, "selection clears after the error");
}

#[test]
fn clear_selection_resets_selected_peg() {
    let mut game = HanoiGame::new(3);
    game.select_peg(0);
    assert_eq!(game.selected_peg, Some(0));
    game.clear_selection();
    assert_eq!(game.selected_peg, None);
}

#[test]
fn top_disk_reports_top_or_none() {
    let game = HanoiGame::new(3);
    assert_eq!(game.top_disk(0), Some(1));
    assert_eq!(game.top_disk(1), None);
    assert_eq!(game.top_disk(9), None, "out-of-range peg has no disk");
}

#[test]
fn is_valid_move_rejects_out_of_range_pegs() {
    let game = HanoiGame::new(3);
    assert!(!game.is_valid_move(0, 3));
    assert!(!game.is_valid_move(3, 0));
    assert!(!game.is_valid_move(9, 9));
}
