//! Integration tests for the English draughts (checkers) core
//! rules. Positions are built by hand with `from_board` so each
//! rule is exercised in isolation.
//!
//! Board reminder: `(file, rank)`, ranks 0 (top, Black crownhead)
//! to 7 (bottom, Red crownhead); dark squares have
//! `(file + rank) % 2 == 1`. Red moves toward decreasing rank;
//! Black toward increasing rank. Red moves first.

use checkers_core::{BOARD_SIZE, CheckersGame, Color, GameState, MoveError, Piece, best_turn};

/// Empty board with pieces placed at `(square, piece)` pairs.
fn setup(pieces: &[((usize, usize), Piece)], current: Color) -> CheckersGame {
    let mut board = [[None; BOARD_SIZE]; BOARD_SIZE];
    for &(sq, piece) in pieces {
        board[sq.0][sq.1] = Some(piece);
    }
    CheckersGame::from_board(board, current)
}

fn man(color: Color) -> Piece {
    Piece::Man(color)
}

fn king(color: Color) -> Piece {
    Piece::King(color)
}

#[test]
fn initial_position_is_standard() {
    let game = CheckersGame::new();
    assert_eq!(game.current_player, Color::Red);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.piece_count(Color::Red), 12);
    assert_eq!(game.piece_count(Color::Black), 12);
    assert_eq!(game.king_count(Color::Red), 0);
    assert_eq!(game.king_count(Color::Black), 0);
    // Black men occupy ranks 0..3, Red men ranks 5..8, dark squares only.
    for file in 0..BOARD_SIZE {
        for rank in 0..BOARD_SIZE {
            let piece = game.piece_at((file, rank));
            if (file + rank) % 2 == 0 {
                assert_eq!(piece, None, "light square {file},{rank}");
            } else if rank < 3 {
                assert_eq!(piece, Some(man(Color::Black)));
            } else if rank > 4 {
                assert_eq!(piece, Some(man(Color::Red)));
            } else {
                assert_eq!(piece, None);
            }
        }
    }
}

#[test]
fn opening_has_seven_legal_turns_for_red() {
    let game = CheckersGame::new();
    let turns = game.legal_turns();
    assert_eq!(turns.len(), 7);
    assert!(
        turns
            .iter()
            .all(|t| t.path.len() == 2 && t.captures.is_empty() && !t.crowned),
        "opening turns are single quiet steps"
    );
    // Only rank-5 men can move (ranks 6,7 are blocked by their own).
    assert!(turns.iter().all(|t| t.path[0].1 == 5));
}

#[test]
fn man_steps_forward_diagonally_only() {
    let mut game = setup(
        &[((2, 3), man(Color::Red)), ((5, 6), man(Color::Black))],
        Color::Red,
    );
    let outcome = game.make_step((2, 3), (1, 2)).expect("forward step");
    assert_eq!(outcome.captured, None);
    assert!(outcome.turn_passed);
    assert!(!outcome.must_jump_again);
    assert_eq!(game.piece_at((1, 2)), Some(man(Color::Red)));
    assert_eq!(game.current_player, Color::Black);

    // The same man may not step backward (rank increases for Red).
    let mut game = setup(
        &[((2, 3), man(Color::Red)), ((5, 6), man(Color::Black))],
        Color::Red,
    );
    assert_eq!(game.make_step((2, 3), (3, 4)), Err(MoveError::IllegalMove));
    // A non-diagonal slide is never legal either (also a dark square,
    // so the rejection is about the shape, not the square).
    assert_eq!(game.make_step((2, 3), (4, 3)), Err(MoveError::IllegalMove));
}

#[test]
fn king_steps_in_any_diagonal_direction() {
    let mut game = setup(
        &[((3, 4), king(Color::Red)), ((1, 0), man(Color::Black))],
        Color::Red,
    );
    game.make_step((3, 4), (4, 5)).expect("king backward step");
    assert_eq!(game.piece_at((4, 5)), Some(king(Color::Red)));
    assert_eq!(game.current_player, Color::Black);
}

#[test]
fn jump_removes_captured_piece_and_passes_turn() {
    let mut game = setup(
        &[
            ((2, 5), man(Color::Red)),
            ((3, 4), man(Color::Black)),
            ((7, 0), man(Color::Black)),
        ],
        Color::Red,
    );
    let outcome = game.make_step((2, 5), (4, 3)).expect("jump");
    assert_eq!(outcome.captured, Some((3, 4)));
    assert!(!outcome.must_jump_again);
    assert!(outcome.turn_passed);
    assert_eq!(game.piece_at((3, 4)), None);
    assert_eq!(game.piece_at((4, 3)), Some(man(Color::Red)));
    assert_eq!(game.piece_count(Color::Black), 1);
    assert_eq!(game.current_player, Color::Black);
}

#[test]
fn capture_is_mandatory() {
    // Red's man on (2,5) can jump Black on (3,4); another Red man on
    // (6,5) has a quiet step to (5,4) — that step must be rejected
    // while the capture exists.
    let mut game = setup(
        &[
            ((2, 5), man(Color::Red)),
            ((6, 5), man(Color::Red)),
            ((3, 4), man(Color::Black)),
            ((0, 1), man(Color::Black)),
        ],
        Color::Red,
    );
    assert_eq!(game.make_step((6, 5), (5, 4)), Err(MoveError::IllegalMove));
    let turns = game.legal_turns();
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].path, [(2, 5), (4, 3)]);
    assert_eq!(turns[0].captures, [(3, 4)]);
}

#[test]
fn man_jumps_forward_only_but_king_jumps_any_way() {
    // Black man behind a Red man (relative to Red's advance):
    // Red must approach from the other side to jump it.
    let mut game = setup(
        &[
            ((4, 3), man(Color::Red)),
            ((3, 4), man(Color::Black)),
            ((0, 7), man(Color::Black)),
        ],
        Color::Red,
    );
    // Backward jump over (3,4) to (2,5) is not allowed for a man.
    assert_eq!(game.make_step((4, 3), (2, 5)), Err(MoveError::IllegalMove));

    let mut game = setup(
        &[
            ((4, 3), king(Color::Red)),
            ((3, 4), man(Color::Black)),
            ((0, 7), man(Color::Black)),
        ],
        Color::Red,
    );
    let outcome = game.make_step((4, 3), (2, 5)).expect("king backward jump");
    assert_eq!(outcome.captured, Some((3, 4)));
}

#[test]
fn multi_jump_must_continue_with_same_piece() {
    // Red (1,7?) — use: Red man (0,5) jumps (1,4)->(2,3), then
    // (3,2)->(4,1). After the first hop the same piece must continue.
    let mut game = setup(
        &[
            ((0, 5), man(Color::Red)),
            ((1, 4), man(Color::Black)),
            ((3, 2), man(Color::Black)),
            ((7, 6), man(Color::Black)),
        ],
        Color::Red,
    );
    let first = game.make_step((0, 5), (2, 3)).expect("first jump");
    assert!(first.must_jump_again);
    assert!(!first.turn_passed);
    assert_eq!(game.current_player, Color::Red, "turn has not passed");
    assert_eq!(game.jump_from(), Some((2, 3)));

    // legal_turns offers nothing mid-jump; legal_steps is only the
    // jumping piece's continuation.
    assert!(game.legal_turns().is_empty());
    assert_eq!(game.legal_steps(), [((2, 3), ((4, 1), Some((3, 2))))]);

    let second = game.make_step((2, 3), (4, 1)).expect("second jump");
    assert!(!second.must_jump_again);
    assert!(second.turn_passed);
    assert_eq!(game.current_player, Color::Black);
    assert_eq!(game.piece_count(Color::Black), 1);
    assert_eq!(game.piece_at((4, 1)), Some(man(Color::Red)));
}

#[test]
fn multi_jump_branching_enumerates_maximal_sequences_only() {
    // Red man lands on (2,3) after jumping (1,4); from there it may
    // jump (3,2)->(4,1) or (1,2)->(0,1). Both maximal sequences are
    // offered, and neither one-hop prefix is a legal complete turn.
    let game = setup(
        &[
            ((0, 5), man(Color::Red)),
            ((1, 4), man(Color::Black)),
            ((3, 2), man(Color::Black)),
            ((1, 2), man(Color::Black)),
            ((7, 6), man(Color::Black)),
        ],
        Color::Red,
    );
    let turns = game.legal_turns();
    assert_eq!(turns.len(), 2);
    let paths: Vec<&Vec<(usize, usize)>> = turns.iter().map(|t| &t.path).collect();
    assert!(paths.contains(&&vec![(0, 5), (2, 3), (4, 1)]));
    assert!(paths.contains(&&vec![(0, 5), (2, 3), (0, 1)]));
    assert!(turns.iter().all(|t| t.captures.len() == 2));
}

#[test]
fn make_turn_plays_a_whole_multi_jump() {
    let mut game = setup(
        &[
            ((0, 5), man(Color::Red)),
            ((1, 4), man(Color::Black)),
            ((3, 2), man(Color::Black)),
            ((7, 6), man(Color::Black)),
        ],
        Color::Red,
    );
    let turn = game
        .legal_turns()
        .into_iter()
        .find(|t| t.path.len() == 3)
        .expect("the double jump");
    assert_eq!(turn.captures, [(1, 4), (3, 2)]);
    let outcome = game.make_turn(&turn).expect("legal turn");
    assert_eq!(outcome.to, (4, 1));
    assert!(outcome.turn_passed);
    assert_eq!(game.current_player, Color::Black);
    assert_eq!(game.piece_count(Color::Black), 1);
}

#[test]
fn crowning_by_step_ends_turn_with_king() {
    let mut game = setup(
        &[((0, 1), man(Color::Red)), ((6, 7), man(Color::Black))],
        Color::Red,
    );
    let outcome = game.make_step((0, 1), (1, 0)).expect("step onto crown row");
    assert!(outcome.crowned);
    assert!(outcome.turn_passed);
    assert_eq!(game.piece_at((1, 0)), Some(king(Color::Red)));
    assert_eq!(game.current_player, Color::Black);
}

#[test]
fn crowning_by_jump_ends_turn_even_with_a_follow_on_jump() {
    // Red man on (1,2) jumps Black on (2,1), landing on the crown
    // row (3,0). A Black man on (4,1) sits where a newly crowned
    // king could jump back over it to (5,2) — but in English
    // draughts crowning ends the turn, so no continuation is allowed.
    let mut game = setup(
        &[
            ((1, 2), man(Color::Red)),
            ((2, 1), man(Color::Black)),
            ((4, 1), man(Color::Black)),
        ],
        Color::Red,
    );
    let turns = game.legal_turns();
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].path, [(1, 2), (3, 0)]);
    assert!(turns[0].crowned);
    let outcome = game.make_step((1, 2), (3, 0)).expect("crowning jump");
    assert!(outcome.crowned);
    assert!(!outcome.must_jump_again, "crowning ends the turn");
    assert!(outcome.turn_passed);
    assert_eq!(game.piece_at((3, 0)), Some(king(Color::Red)));
    assert_eq!(game.current_player, Color::Black);
}

#[test]
fn capturing_all_opponent_pieces_wins() {
    let mut game = setup(
        &[((2, 5), man(Color::Red)), ((3, 4), man(Color::Black))],
        Color::Red,
    );
    game.make_step((2, 5), (4, 3)).expect("winning jump");
    assert_eq!(
        game.state,
        GameState::GameOver {
            winner: Some(Color::Red)
        }
    );
    assert_eq!(game.winner(), Some(Color::Red));
    assert!(game.legal_turns().is_empty());
    assert_eq!(game.make_step((4, 3), (5, 2)), Err(MoveError::GameOver));
}

#[test]
fn blocked_player_to_move_loses() {
    // Red man on (7,6): its only forward square (6,5) is occupied
    // and its jump landing (5,4) is occupied too, so Red (to move)
    // has no legal turn at all and loses immediately.
    let game = setup(
        &[
            ((7, 6), man(Color::Red)),
            ((6, 5), man(Color::Black)),
            ((5, 4), man(Color::Black)),
            ((0, 1), man(Color::Black)),
        ],
        Color::Red,
    );
    // The jumping landing (5,4) holds a Black piece and (6,5) is
    // occupied, so Red has no move at all and loses immediately.
    assert_eq!(
        game.state,
        GameState::GameOver {
            winner: Some(Color::Black)
        }
    );
    assert!(game.legal_turns().is_empty());
}

#[test]
fn illegal_moves_are_rejected_without_changing_state() {
    let mut game = CheckersGame::new();
    let before = game.board;
    // Opponent's piece.
    assert_eq!(game.make_step((0, 1), (1, 2)), Err(MoveError::WrongColor));
    // Light square / empty source.
    assert_eq!(
        game.make_step((0, 0), (1, 1)),
        Err(MoveError::InvalidSquare)
    );
    assert_eq!(
        game.make_step((3, 4), (2, 3)),
        Err(MoveError::InvalidSquare)
    );
    // Occupied destination (own piece).
    assert_eq!(game.make_step((1, 6), (0, 5)), Err(MoveError::Occupied));
    assert_eq!(game.board, before);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.current_player, Color::Red);
}

#[test]
fn cannot_jump_own_piece_or_without_victim() {
    let mut game = setup(
        &[
            ((2, 5), man(Color::Red)),
            ((3, 4), man(Color::Red)),
            ((0, 1), man(Color::Black)),
        ],
        Color::Red,
    );
    assert_eq!(game.make_step((2, 5), (4, 3)), Err(MoveError::IllegalJump));
    // Empty landing of a jump shape with nothing in between.
    let mut game = setup(
        &[((2, 5), man(Color::Red)), ((0, 1), man(Color::Black))],
        Color::Red,
    );
    assert_eq!(game.make_step((2, 5), (4, 3)), Err(MoveError::IllegalJump));
    assert!(!game.is_game_over());
}

#[test]
fn cannot_choose_another_piece_mid_multi_jump() {
    let mut game = setup(
        &[
            ((0, 5), man(Color::Red)),
            ((6, 5), man(Color::Red)),
            ((1, 4), man(Color::Black)),
            ((3, 2), man(Color::Black)),
            ((7, 6), man(Color::Black)),
        ],
        Color::Red,
    );
    game.make_step((0, 5), (2, 3)).expect("first jump");
    assert_eq!(
        game.make_step((6, 5), (5, 4)),
        Err(MoveError::MustContinueJump)
    );
    assert_eq!(
        game.make_step((2, 3), (1, 2)),
        Err(MoveError::IllegalMove),
        "mid-jump, only jumps continue"
    );
}

#[test]
fn undo_restores_exact_prior_position() {
    let mut game = CheckersGame::new();
    game.make_step((2, 5), (1, 4)).expect("opening step");
    game.make_step((3, 2), (4, 3)).expect("black reply");
    assert_eq!(game.moves_made, 2);

    assert!(game.undo());
    assert_eq!(game.piece_at((4, 3)), None);
    assert_eq!(game.piece_at((3, 2)), Some(man(Color::Black)));
    assert_eq!(game.current_player, Color::Black);

    assert!(game.undo());
    let fresh = CheckersGame::new();
    assert_eq!(game.board, fresh.board);
    assert_eq!(game.current_player, fresh.current_player);
    assert_eq!(game.state, fresh.state);
    assert_eq!(game.moves_made, 0);
    assert!(!game.undo(), "nothing left to undo");
}

#[test]
fn undo_restores_mid_jump_state() {
    let mut game = setup(
        &[
            ((0, 5), man(Color::Red)),
            ((1, 4), man(Color::Black)),
            ((3, 2), man(Color::Black)),
            ((7, 6), man(Color::Black)),
        ],
        Color::Red,
    );
    game.make_step((0, 5), (2, 3)).expect("first jump");
    assert!(game.undo());
    assert_eq!(game.jump_from(), None);
    assert_eq!(game.piece_at((0, 5)), Some(man(Color::Red)));
    assert_eq!(game.piece_at((1, 4)), Some(man(Color::Black)));
    assert_eq!(game.current_player, Color::Red);
}

#[test]
fn ai_takes_the_capture() {
    // The mandatory-capture position: the only legal turn jumps.
    let game = setup(
        &[
            ((2, 5), man(Color::Red)),
            ((6, 5), man(Color::Red)),
            ((3, 4), man(Color::Black)),
            ((0, 1), man(Color::Black)),
        ],
        Color::Red,
    );
    let turn = best_turn(&game, Color::Red).expect("a turn exists");
    assert_eq!(turn.path, [(2, 5), (4, 3)]);
    assert_eq!(turn.captures, [(3, 4)]);
}

#[test]
fn ai_has_no_turn_when_game_is_over() {
    // Only Red pieces remain and it is Black to move: settled over.
    let game = setup(&[((2, 5), man(Color::Red))], Color::Black);
    assert!(game.is_game_over());
    assert_eq!(best_turn(&game, Color::Red), None);
    assert_eq!(best_turn(&game, Color::Black), None);
}

#[test]
fn legal_steps_from_matches_legal_turns_first_hops() {
    let game = CheckersGame::new();
    for turn in game.legal_turns() {
        let steps = game.legal_steps_from(turn.path[0]);
        assert!(
            steps.iter().any(|(to, _)| *to == turn.path[1]),
            "first hop {:?} of {:?} must be a legal step",
            turn.path[1],
            turn.path[0]
        );
    }
    // Blocked pieces and the opponent's pieces offer no steps.
    assert!(game.legal_steps_from((1, 6)).is_empty());
    assert!(game.legal_steps_from((0, 1)).is_empty());
}

#[test]
fn ai_self_play_terminates_with_a_winner() {
    // Greedy-vs-greedy from the standard start, with a generous
    // step cap: every turn either advances a man, crowns, or
    // captures, and captures monotonically reduce the piece count,
    // so greedy self-play finishes well within the cap in practice.
    let mut game = CheckersGame::new();
    let mut turns = 0;
    while !game.is_game_over() && turns < 2000 {
        let turn = best_turn(&game, game.current_player).expect("a turn exists");
        game.make_turn(&turn).expect("AI turn is legal");
        turns += 1;
    }
    assert!(game.is_game_over(), "greedy self-play must finish");
    let winner = game.winner().expect("standard rules have no draw");
    assert_eq!(game.piece_count(winner.opponent()), 0);
}
