//! Integration tests for the Mancala (Kalah) core rules. Positions are
//! built by hand with `from_pits` so each rule is exercised in
//! isolation.
//!
//! Board reminder: South pits 0..6, South store 6; North pits 7..13,
//! North store 13; opposite of pit `i` is `12 - i`. In the `board`
//! helper below, `north[i]` is pit `7 + i`, so South pit `j` faces
//! `north[5 - j]`.

use mancala_core::{
    GameState, MancalaGame, MoveError, MoveOutcome, PIT_COUNT, Player, SOUTH_STORE, TOTAL_SEEDS,
    best_move,
};

/// Assemble a full board from per-side pit arrays and store counts.
fn board(south: [u8; 6], south_store: u8, north: [u8; 6], north_store: u8) -> [u8; PIT_COUNT] {
    let mut pits = [0; PIT_COUNT];
    pits[0..6].copy_from_slice(&south);
    pits[SOUTH_STORE] = south_store;
    pits[7..13].copy_from_slice(&north);
    pits[13] = north_store;
    pits
}

#[test]
fn initial_position_is_standard_kalah() {
    let game = MancalaGame::new();
    assert_eq!(game.current_player, Player::South);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.pits[0..6], [4, 4, 4, 4, 4, 4]);
    assert_eq!(game.pits[7..13], [4, 4, 4, 4, 4, 4]);
    assert_eq!(game.scores(), (0, 0));
    assert_eq!(game.total_seeds(), u32::from(TOTAL_SEEDS));
}

#[test]
fn legal_moves_at_start_cover_both_sides() {
    let game = MancalaGame::new();
    assert_eq!(game.legal_moves(Player::South), [0, 1, 2, 3, 4, 5]);
    assert_eq!(game.legal_moves(Player::North), [7, 8, 9, 10, 11, 12]);
}

#[test]
fn sowing_drops_one_seed_per_pit() {
    let mut game = MancalaGame::new();
    let outcome = game.make_move(0).expect("pit 0 is playable");
    assert_eq!(outcome.last_pit, 4);
    assert_eq!(outcome.captured, 0);
    assert!(!outcome.extra_turn);
    assert_eq!(game.pits[0], 0);
    assert_eq!(game.pits[1..5], [5, 5, 5, 5]);
    assert_eq!(game.pits[5], 4);
    assert_eq!(game.store_seeds(Player::South), 0);
    assert_eq!(game.current_player, Player::North);
    assert_eq!(game.moves_made, 1);
}

#[test]
fn last_seed_in_own_store_grants_extra_turn() {
    let mut game = MancalaGame::new();
    // Pit 2 holds 4 seeds: they land in 3, 4, 5, and the South store.
    let outcome = game.make_move(2).expect("pit 2 is playable");
    assert_eq!(outcome.last_pit, SOUTH_STORE);
    assert!(outcome.extra_turn);
    assert_eq!(outcome.captured, 0);
    assert_eq!(game.store_seeds(Player::South), 1);
    assert_eq!(game.pits[2], 0);
    assert_eq!(game.current_player, Player::South);
}

#[test]
fn sowing_continues_past_store_into_opponent_side() {
    let mut game = MancalaGame::new();
    let outcome = game.make_move(5).expect("pit 5 is playable");
    assert_eq!(outcome.last_pit, 9);
    assert!(!outcome.extra_turn);
    assert_eq!(game.pits[5], 0);
    assert_eq!(game.store_seeds(Player::South), 1);
    assert_eq!(game.pits[7..10], [5, 5, 5]);
    assert_eq!(game.current_player, Player::North);
}

#[test]
fn sowing_skips_opponent_store() {
    // North sows 8 seeds from pit 12; the 7th would land in South's
    // store (6) and must skip to pit 7 instead.
    let pits = board([2, 0, 0, 0, 0, 0], 0, [1, 0, 0, 0, 0, 8], 0);
    let mut game = MancalaGame::from_pits(pits, Player::North);
    let outcome = game.make_move(12).expect("pit 12 is playable");
    assert_eq!(outcome.last_pit, 7);
    assert_eq!(game.store_seeds(Player::South), 0, "opponent store skipped");
    assert_eq!(game.store_seeds(Player::North), 1);
    assert_eq!(game.pits[0], 3);
    assert_eq!(game.pits[7], 2);
    assert_eq!(game.current_player, Player::South);
}

#[test]
fn last_seed_in_empty_own_pit_captures_opposite() {
    // South plays pit 0 (2 seeds): they land in pit 1 and the empty
    // pit 2, capturing pit 2's seed plus pit 10's five seeds.
    let pits = board([2, 0, 0, 1, 0, 0], 0, [0, 2, 0, 5, 0, 0], 0);
    let mut game = MancalaGame::from_pits(pits, Player::South);
    let outcome = game.make_move(0).expect("pit 0 is playable");
    assert_eq!(outcome.last_pit, 2);
    assert_eq!(outcome.captured, 6);
    assert!(!outcome.extra_turn);
    assert_eq!(game.store_seeds(Player::South), 6);
    assert_eq!(game.pits[2], 0);
    assert_eq!(game.pits[10], 0);
    assert_eq!(game.pits[1], 1);
    assert_eq!(game.current_player, Player::North);
}

#[test]
fn capture_with_empty_opposite_takes_only_the_last_seed() {
    // Same shape as above, but the opposite pit (10) is empty: the
    // literal Kalah capture rule still banks the last seed.
    let pits = board([2, 0, 0, 1, 0, 0], 0, [0, 2, 0, 0, 0, 0], 0);
    let mut game = MancalaGame::from_pits(pits, Player::South);
    let outcome = game.make_move(0).expect("pit 0 is playable");
    assert_eq!(outcome.captured, 1);
    assert_eq!(game.store_seeds(Player::South), 1);
    assert_eq!(game.pits[2], 0);
}

#[test]
fn no_capture_when_last_seed_lands_on_opponent_side() {
    // South's last seed lands in North's empty pit 7: no capture, the
    // seed stays there.
    let pits = board([1, 0, 0, 0, 0, 2], 0, [0, 0, 3, 0, 0, 0], 0);
    let mut game = MancalaGame::from_pits(pits, Player::South);
    let outcome = game.make_move(5).expect("pit 5 is playable");
    assert_eq!(outcome.last_pit, 7);
    assert_eq!(outcome.captured, 0);
    assert_eq!(game.pits[7], 1);
    assert_eq!(game.store_seeds(Player::South), 1);
}

#[test]
fn emptying_own_side_ends_game_and_sweeps_opponent_seeds() {
    // South's only seed goes to the store, emptying South's side; the
    // game ends and North's three seeds are swept into North's store.
    let pits = board([0, 0, 0, 0, 0, 1], 20, [3, 0, 0, 0, 0, 0], 20);
    let mut game = MancalaGame::from_pits(pits, Player::South);
    let outcome = game.make_move(5).expect("pit 5 is playable");
    assert!(outcome.extra_turn, "last seed landed in the store");
    assert_eq!(
        game.state,
        GameState::GameOver {
            winner: Some(Player::North)
        }
    );
    assert_eq!(game.scores(), (21, 23));
    assert_eq!(game.side_total(Player::North), 0);
    assert!(game.legal_moves(Player::South).is_empty());
    assert!(game.legal_moves(Player::North).is_empty());
}

#[test]
fn equal_final_stores_is_a_draw() {
    let pits = board([0, 0, 0, 0, 0, 1], 23, [0, 1, 0, 0, 0, 0], 23);
    let mut game = MancalaGame::from_pits(pits, Player::South);
    game.make_move(5).expect("pit 5 is playable");
    assert_eq!(game.state, GameState::GameOver { winner: None });
    assert_eq!(game.scores(), (24, 24));
    assert_eq!(game.winner(), None);
}

#[test]
fn from_pits_settles_already_finished_position() {
    // South's side is already empty, so construction sweeps North's
    // seeds and finishes the game immediately.
    let pits = board([0, 0, 0, 0, 0, 0], 10, [5, 0, 0, 0, 0, 0], 10);
    let game = MancalaGame::from_pits(pits, Player::South);
    assert_eq!(
        game.state,
        GameState::GameOver {
            winner: Some(Player::North)
        }
    );
    assert_eq!(game.scores(), (10, 15));
}

#[test]
fn illegal_moves_are_rejected_without_changing_state() {
    let mut game = MancalaGame::new();
    let before = game.pits;
    assert_eq!(game.make_move(7), Err(MoveError::WrongSide));
    assert_eq!(game.make_move(SOUTH_STORE), Err(MoveError::InvalidPit));
    assert_eq!(game.make_move(13), Err(MoveError::InvalidPit));
    assert_eq!(game.make_move(PIT_COUNT), Err(MoveError::InvalidPit));
    assert_eq!(game.pits, before);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.current_player, Player::South);

    let pits = board([0, 2, 0, 0, 0, 0], 0, [1, 0, 0, 0, 0, 0], 0);
    let mut sparse = MancalaGame::from_pits(pits, Player::South);
    assert_eq!(sparse.make_move(0), Err(MoveError::EmptyPit));
}

#[test]
fn moves_after_game_over_are_rejected() {
    let pits = board([0, 0, 0, 0, 0, 1], 20, [3, 0, 0, 0, 0, 0], 20);
    let mut game = MancalaGame::from_pits(pits, Player::South);
    game.make_move(5).expect("final move");
    assert!(game.is_game_over());
    assert_eq!(game.make_move(5), Err(MoveError::GameOver));
    assert_eq!(game.make_move(7), Err(MoveError::GameOver));
}

#[test]
fn undo_restores_exact_prior_position() {
    let mut game = MancalaGame::new();
    game.make_move(2).expect("extra-turn move");
    game.make_move(3).expect("second move");
    assert_eq!(game.moves_made, 2);
    assert_eq!(game.current_player, Player::North);

    assert!(game.undo());
    assert_eq!(game.moves_made, 1);
    assert_eq!(game.current_player, Player::South);
    assert_eq!(game.pits[3], 5);

    assert!(game.undo());
    let fresh = MancalaGame::new();
    assert_eq!(game.pits, fresh.pits);
    assert_eq!(game.current_player, fresh.current_player);
    assert_eq!(game.state, fresh.state);
    assert_eq!(game.moves_made, 0);
    assert!(!game.undo(), "nothing left to undo");
}

#[test]
fn ai_takes_the_big_capture() {
    // South pit 0 captures 8 seeds (last seed + pit 10's seven);
    // every other move gains at most one seed.
    let pits = board([2, 0, 0, 0, 0, 4], 10, [0, 0, 0, 7, 0, 3], 10);
    let game = MancalaGame::from_pits(pits, Player::South);
    assert_eq!(best_move(&game, Player::South), Some(0));
}

#[test]
fn ai_has_no_move_when_game_is_over() {
    let pits = board([0, 0, 0, 0, 0, 0], 10, [5, 0, 0, 0, 0, 0], 10);
    let game = MancalaGame::from_pits(pits, Player::South);
    assert_eq!(best_move(&game, Player::South), None);
    assert_eq!(best_move(&game, Player::North), None);
}

#[test]
fn ai_self_play_conserves_seeds_and_terminates() {
    let mut game = MancalaGame::new();
    let mut steps = 0;
    while !game.is_game_over() && steps < 1000 {
        let pit = best_move(&game, game.current_player).expect("a move exists");
        game.make_move(pit).expect("AI move is legal");
        assert_eq!(game.total_seeds(), u32::from(TOTAL_SEEDS));
        steps += 1;
    }
    assert!(game.is_game_over(), "greedy self-play must finish");
    let (south, north) = game.scores();
    assert_eq!(u32::from(south) + u32::from(north), u32::from(TOTAL_SEEDS));
    match game.winner() {
        Some(Player::South) => assert!(south > north),
        Some(Player::North) => assert!(north > south),
        None => assert_eq!(south, north),
    }
}

/// Drive a move stepwise to completion, returning its outcome: the
/// front-end form of `make_move` (begin, sow seed by seed, finish).
fn stepwise_move(game: &mut MancalaGame, pit: usize) -> MoveOutcome {
    game.begin_move(pit).expect("pit is playable");
    while game.sow_next_seed().is_some() {}
    game.finish_move()
        .expect("hand empty after sowing all seeds")
}

#[test]
fn stepwise_sowing_drops_one_seed_at_a_time() {
    let mut game = MancalaGame::new();
    game.begin_move(0).expect("pit 0 is playable");
    assert!(game.is_sowing());
    assert_eq!(game.pits[0], 0, "seeds are picked up at once");
    assert_eq!(game.seeds_in_hand(), 4);
    assert_eq!(game.sow_position(), Some(0));

    assert_eq!(game.sow_next_seed(), Some(1));
    assert_eq!(game.pits[1], 5);
    assert_eq!(game.seeds_in_hand(), 3);
    assert_eq!(game.sow_position(), Some(1));

    let mut landed = vec![1];
    while let Some(pit) = game.sow_next_seed() {
        landed.push(pit);
    }
    assert_eq!(landed, [1, 2, 3, 4]);
    assert_eq!(game.seeds_in_hand(), 0);
    assert_eq!(game.sow_next_seed(), None, "hand is empty");
    assert!(game.is_sowing(), "still awaiting resolution");

    let outcome = game.finish_move().expect("hand empty");
    assert_eq!(outcome.last_pit, 4);
    assert_eq!(outcome.captured, 0);
    assert!(!outcome.extra_turn);
    assert!(!game.is_sowing());
    assert_eq!(game.sow_position(), None);
    assert_eq!(game.pits[1..5], [5, 5, 5, 5]);
    assert_eq!(game.current_player, Player::North);
}

#[test]
fn next_sowing_pit_aims_at_the_upcoming_drop() {
    let mut game = MancalaGame::new();
    assert_eq!(game.next_sowing_pit(), None, "no move in progress");

    // South sows pit 5: the hand aims at the store, then 7, 8, 9.
    game.begin_move(5).expect("pit 5 is playable");
    assert_eq!(game.sow_position(), Some(5));
    for expected in [SOUTH_STORE, 7, 8, 9] {
        assert_eq!(game.next_sowing_pit(), Some(expected));
        assert_eq!(game.sow_next_seed(), Some(expected));
    }
    assert_eq!(
        game.next_sowing_pit(),
        None,
        "hand empty, awaiting resolution"
    );
    assert_eq!(game.sow_position(), Some(9));
    game.finish_move()
        .expect("hand empty after sowing all seeds");
    assert_eq!(game.next_sowing_pit(), None);
}

#[test]
fn next_sowing_pit_skips_the_opponent_store() {
    // North sows 8 seeds from pit 12; after landing in pit 5 the
    // hand must aim past South's store (6) at pit 7.
    let pits = board([2, 0, 0, 0, 0, 0], 0, [1, 0, 0, 0, 0, 8], 0);
    let mut game = MancalaGame::from_pits(pits, Player::North);
    game.begin_move(12).expect("pit 12 is playable");
    for expected in [13, 0, 1, 2, 3, 4, 5] {
        assert_eq!(game.sow_next_seed(), Some(expected));
    }
    assert_eq!(game.next_sowing_pit(), Some(7));
    assert!(game.undo());
    assert_eq!(game.next_sowing_pit(), None, "undo cancels the sow");
}

#[test]
fn stepwise_capture_matches_atomic_move() {
    // Same capture position as `last_seed_in_empty_own_pit_captures_opposite`,
    // played both ways: seed by seed must land on exactly the same
    // board, turn, and outcome as the atomic `make_move`.
    let pits = board([2, 0, 0, 1, 0, 0], 0, [0, 2, 0, 5, 0, 0], 0);
    let mut stepwise = MancalaGame::from_pits(pits, Player::South);
    let mut atomic = MancalaGame::from_pits(pits, Player::South);

    let stepwise_outcome = stepwise_move(&mut stepwise, 0);
    let atomic_outcome = atomic.make_move(0).expect("pit 0 is playable");

    assert_eq!(stepwise_outcome, atomic_outcome);
    assert_eq!(stepwise_outcome.captured, 6);
    assert_eq!(stepwise.pits, atomic.pits);
    assert_eq!(stepwise.current_player, atomic.current_player);
    assert_eq!(stepwise.state, atomic.state);
    assert_eq!(stepwise.moves_made, atomic.moves_made);
}

#[test]
fn stepwise_final_move_settles_the_game() {
    // South's only seed goes to the store, ending the game; played
    // stepwise this must settle exactly like the atomic move.
    let pits = board([0, 0, 0, 0, 0, 1], 20, [3, 0, 0, 0, 0, 0], 20);
    let mut game = MancalaGame::from_pits(pits, Player::South);
    let outcome = stepwise_move(&mut game, 5);
    assert!(outcome.extra_turn, "last seed landed in the store");
    assert_eq!(game.scores(), (21, 23));
    assert_eq!(
        game.state,
        GameState::GameOver {
            winner: Some(Player::North)
        }
    );
}

#[test]
fn second_move_is_rejected_while_sowing() {
    let mut game = MancalaGame::new();
    game.begin_move(0).expect("pit 0 is playable");
    assert_eq!(game.begin_move(1), Err(MoveError::MoveInProgress));
    assert_eq!(game.make_move(1), Err(MoveError::MoveInProgress));
    assert_eq!(game.finish_move(), None, "seeds remain in hand");
    // The rejected attempts did not disturb the sow in progress.
    assert_eq!(game.seeds_in_hand(), 4);
    assert_eq!(game.pits[1], 4);

    while game.sow_next_seed().is_some() {}
    assert!(game.finish_move().is_some());
    assert_eq!(game.current_player, Player::North);
    game.begin_move(7).expect("pit 7 is playable for North");
}

#[test]
fn no_moves_are_legal_while_sowing() {
    let mut game = MancalaGame::new();
    game.begin_move(0).expect("pit 0 is playable");
    for pit in 0..PIT_COUNT {
        assert!(
            !game.is_legal_move(pit),
            "pit {pit} must not be legal mid-sow"
        );
    }
    assert!(game.legal_moves(Player::South).is_empty());
    assert!(game.legal_moves(Player::North).is_empty());

    while game.sow_next_seed().is_some() {}
    game.finish_move()
        .expect("hand empty after sowing all seeds");
    assert!(!game.legal_moves(Player::North).is_empty());
}

#[test]
fn undo_cancels_an_in_progress_sow() {
    let mut game = MancalaGame::new();
    game.begin_move(0).expect("pit 0 is playable");
    assert_eq!(game.sow_next_seed(), Some(1));
    assert_eq!(game.sow_next_seed(), Some(2));

    assert!(game.undo());
    assert!(!game.is_sowing());
    assert_eq!(game.seeds_in_hand(), 0);
    assert_eq!(game.sow_position(), None);
    assert_eq!(game.sow_next_seed(), None);
    assert_eq!(game.finish_move(), None);

    let fresh = MancalaGame::new();
    assert_eq!(game.pits, fresh.pits);
    assert_eq!(game.current_player, Player::South);
    assert_eq!(game.moves_made, 0);
}
