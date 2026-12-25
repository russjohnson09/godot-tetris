//! Chinese checkers rules tests over hand-built positions.

use chinese_checkers_core::{
    ChineseCheckersGame, Corner, Cube, GameStatus, Turn, corners_for_count,
};

fn cube(x: i8, y: i8, z: i8) -> Cube {
    Cube::new(x, y, z)
}

fn two_player(pieces: &[(Cube, usize)], current: usize) -> ChineseCheckersGame {
    ChineseCheckersGame::from_position(pieces, &[Corner::ZMinus, Corner::ZPlus], current)
}

#[test]
fn starting_position_2p_has_ten_pieces_each_in_opposite_points() {
    let game = ChineseCheckersGame::new();
    assert_eq!(game.player_count(), 2);
    assert_eq!(game.pieces_of(0).len(), 10);
    assert_eq!(game.pieces_of(1).len(), 10);
    for piece in game.pieces_of(0) {
        assert!(Corner::ZMinus.contains(piece));
    }
    for piece in game.pieces_of(1) {
        assert!(Corner::ZPlus.contains(piece));
    }
    assert_eq!(game.current_player, 0);
}

#[test]
fn quiet_step_advances_turn_and_jump_requires_filled_middle_and_empty_landing() {
    // P0 piece at centre, P1 piece beside it, hole beyond empty:
    // both a step (other directions) and a jump exist.
    let mut game = two_player(
        &[
            (cube(0, 0, 0), 0),
            (cube(1, -1, 0), 1),
            (cube(-4, -4, 8), 1),
        ],
        0,
    );
    let steps = game.legal_steps_from(cube(0, 0, 0));
    let jump = steps.iter().find(|s| s.jumped == Some(cube(1, -1, 0)));
    assert_eq!(jump.unwrap().to, cube(2, -2, 0));
    let outcome = game.make_step(cube(0, 0, 0), cube(0, 1, -1)).unwrap();
    assert!(outcome.turn_ended);
    assert_eq!(game.current_player, 1);
}

#[test]
fn cannot_jump_over_empty_hole_or_land_on_occupied_hole() {
    let mut game = two_player(
        &[
            (cube(0, 0, 0), 0),
            (cube(2, -2, 0), 1), // landing occupied, middle empty
            (cube(1, 0, -1), 1),
            (cube(2, 0, -2), 1), // landing occupied with middle filled
        ],
        0,
    );
    let steps = game.legal_steps_from(cube(0, 0, 0));
    assert!(steps.iter().all(|s| s.to != cube(2, -2, 0)));
    assert!(steps.iter().all(|s| s.to != cube(2, 0, -2)));
    assert!(game.make_step(cube(0, 0, 0), cube(2, -2, 0)).is_err());
}

#[test]
fn jump_chain_must_stay_with_same_piece_and_may_stop_anytime() {
    // P0 at (0,0,0); P1 pieces at (1,-1,0) and (2,-1,-1)?? Build a
    // two-jump chain: jump over (1,-1,0) to (2,-2,0); from there
    // direction (0,1,-1)?? over (2,-1,-1) to (2,0,-2).
    let mut game = two_player(
        &[
            (cube(0, 0, 0), 0),
            (cube(1, -1, 0), 1),
            (cube(2, -1, -1), 1),
            (cube(0, 4, -4), 1),
        ],
        0,
    );
    let first = game.make_step(cube(0, 0, 0), cube(2, -2, 0)).unwrap();
    assert!(first.can_jump_again);
    assert!(!first.turn_ended);
    assert_eq!(game.current_player, 0);
    assert_eq!(game.mid_jump_piece(), Some(cube(2, -2, 0)));
    // Another piece cannot move mid-chain.
    assert!(game.legal_steps_from(cube(2, -1, -1)).is_empty());
    // Stop voluntarily.
    game.end_turn().unwrap();
    assert_eq!(game.current_player, 1);
}

#[test]
fn chain_jump_uses_make_step_continuation() {
    let mut game = two_player(
        &[
            (cube(0, 0, 0), 0),
            (cube(1, -1, 0), 1),
            (cube(2, -1, -1), 1),
            (cube(0, 4, -4), 1),
        ],
        0,
    );
    game.make_step(cube(0, 0, 0), cube(2, -2, 0)).unwrap();
    let second = game.make_step(cube(2, -2, 0), cube(2, 0, -2)).unwrap();
    assert!(second.turn_ended); // no further jumps from there
    assert_eq!(game.current_player, 1);
    assert_eq!(game.piece_at(cube(2, 0, -2)), Some(0));
    // Jumped pieces are never captured.
    assert_eq!(game.piece_at(cube(1, -1, 0)), Some(1));
    assert_eq!(game.piece_at(cube(2, -1, -1)), Some(1));
}

#[test]
fn cannot_jump_the_same_piece_twice_in_one_turn() {
    // P0 at (0,0,0) jumps over (1,-1,0) to (2,-2,0). From there,
    // jumping back over (1,-1,0) would land on the visited origin
    // (0,0,0) — both rules forbid it.
    let mut game = two_player(
        &[(cube(0, 0, 0), 0), (cube(1, -1, 0), 1), (cube(0, 4, -4), 1)],
        0,
    );
    game.make_step(cube(0, 0, 0), cube(2, -2, 0)).unwrap();
    let steps = game.legal_steps_from(cube(2, -2, 0));
    assert!(steps.iter().all(|s| s.jumped != Some(cube(1, -1, 0))));
    assert!(game.make_step(cube(2, -2, 0), cube(0, 0, 0)).is_err());
}

#[test]
fn filling_the_target_point_wins() {
    // P0 occupies 9 target (ZPlus, top point) holes; the empty one
    // is the base hole (-1,-4,5) and P0's tenth piece steps in
    // from (0,-4,4).
    let mut pieces: Vec<(Cube, usize)> = Corner::ZPlus
        .cells()
        .into_iter()
        .filter(|c| *c != cube(-1, -4, 5))
        .map(|c| (c, 0))
        .collect();
    pieces.push((cube(0, -4, 4), 0));
    pieces.push((cube(4, 4, -8), 1));
    let mut game = two_player(&pieces, 0);
    game.make_step(cube(0, -4, 4), cube(-1, -4, 5)).unwrap();
    assert_eq!(game.status(), GameStatus::Won(0));
    assert_eq!(game.winner(), Some(0));
    assert!(game.is_game_over());
}

#[test]
fn legal_turns_include_steps_and_chain_prefixes() {
    let game = two_player(
        &[
            (cube(0, 0, 0), 0),
            (cube(1, -1, 0), 1),
            (cube(2, -1, -1), 1),
        ],
        0,
    );
    let turns = game.legal_turns();
    // Quiet steps to free neighbours of (0,0,0): 5 (one neighbour
    // is occupied) + chain prefixes [.., (2,-2,0)] and
    // [.., (2,-2,0), (2,0,-2)].
    assert!(
        turns
            .iter()
            .any(|t| t.path == vec![cube(0, 0, 0), cube(2, -2, 0)])
    );
    assert!(
        turns
            .iter()
            .any(|t| t.path == vec![cube(0, 0, 0), cube(2, -2, 0), cube(2, 0, -2)])
    );
    assert!(
        turns
            .iter()
            .any(|t| t.path.len() == 2 && t.path[1] == cube(0, 1, -1))
    );
}

#[test]
fn make_turn_applies_a_whole_chain_and_rejects_illegal_paths_atomically() {
    let mut game = two_player(
        &[
            (cube(0, 0, 0), 0),
            (cube(1, -1, 0), 1),
            (cube(2, -1, -1), 1),
        ],
        0,
    );
    let bad = Turn {
        path: vec![cube(0, 0, 0), cube(3, -3, 0)],
    };
    assert!(game.make_turn(&bad).is_err());
    assert_eq!(game.piece_at(cube(0, 0, 0)), Some(0));
    assert_eq!(game.current_player, 0);

    let good = Turn {
        path: vec![cube(0, 0, 0), cube(2, -2, 0), cube(2, 0, -2)],
    };
    game.make_turn(&good).unwrap();
    assert_eq!(game.piece_at(cube(2, 0, -2)), Some(0));
    assert_eq!(game.current_player, 1);
}

#[test]
fn pass_is_only_allowed_when_hemmed_in() {
    // P0's only piece at the centre surrounded by P1 pieces on all
    // six neighbours, with every landing hole occupied too.
    let center = cube(0, 0, 0);
    let mut pieces = vec![(center, 0)];
    for dir in Cube::DIRECTIONS {
        pieces.push((center.neighbor(dir), 1));
        pieces.push((center.neighbor(dir).neighbor(dir), 1));
    }
    let mut game = two_player(&pieces, 0);
    assert!(!game.has_legal_moves());
    game.pass_turn().unwrap();
    assert_eq!(game.current_player, 1);

    let mut free = ChineseCheckersGame::new();
    assert!(free.pass_turn().is_err());
}

#[test]
fn player_count_setups() {
    assert_eq!(corners_for_count(3).unwrap().len(), 3);
    assert_eq!(corners_for_count(4).unwrap().len(), 4);
    assert_eq!(corners_for_count(6).unwrap().len(), 6);
    assert!(corners_for_count(5).is_none());
    assert!(corners_for_count(1).is_none());
    for count in [3usize, 4, 6] {
        let game = ChineseCheckersGame::new_with_player_count(count).unwrap();
        let total: usize = (0..count).map(|p| game.pieces_of(p).len()).sum();
        assert_eq!(total, count * 10);
    }
    let six = ChineseCheckersGame::new_with_player_count(6).unwrap();
    for p in 0..6 {
        assert_eq!(six.player_target(p), six.player_home(p).opposite());
    }
}

#[test]
fn undo_restores_position_and_turn() {
    let mut game = ChineseCheckersGame::new();
    let turn = game.legal_turns()[0].clone();
    game.make_turn(&turn).unwrap();
    let after = game.current_player;
    assert_eq!(after, 1);
    // make_turn snapshots per step; undo until back at the start.
    while game.undo() {}
    assert_eq!(game.current_player, 0);
    assert!(
        game.pieces_of(0)
            .iter()
            .all(|&c| Corner::ZMinus.contains(c))
    );
}

#[test]
fn moving_opponents_piece_is_rejected() {
    let mut game = ChineseCheckersGame::new();
    let opponent_piece = game.pieces_of(1)[0];
    assert!(game.legal_steps_from(opponent_piece).is_empty());
    assert!(
        game.make_step(opponent_piece, opponent_piece.neighbor(Cube::DIRECTIONS[0]))
            .is_err()
    );
}
