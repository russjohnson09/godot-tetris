//! Integration tests for the wine glasses puzzle rules.

use wine_glasses_core::{FlippedEvent, GameState, WineGlassGame, GLASS_COUNT, OPTIMAL_MOVES};

/// Applies one full turn: selects (toggles) the three given glasses.
fn turn(game: &mut WineGlassGame, picks: [usize; 3]) -> FlippedEvent {
    let mut last = FlippedEvent::Ignored;
    for &i in &picks {
        last = game.toggle(i);
    }
    last
}

#[test]
fn initial_position_all_glasses_down() {
    let game = WineGlassGame::new();
    assert_eq!(game.glasses, [false, false, false, false]);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.upright_count(), 0);
}

#[test]
fn selecting_two_glasses_does_not_flip_yet() {
    let mut game = WineGlassGame::new();
    assert_eq!(game.toggle(0), FlippedEvent::Selected);
    assert_eq!(game.toggle(1), FlippedEvent::Selected);
    assert_eq!(game.glasses, [false; 4], "no flip before the third pick");
    assert_eq!(game.moves_made, 0);
    assert!(game.is_selected(0));
    assert!(game.is_selected(1));
    assert!(!game.is_selected(2));
}

#[test]
fn selecting_third_glass_flips_all_three() {
    let mut game = WineGlassGame::new();
    let event = turn(&mut game, [0, 1, 2]);
    assert_eq!(event, FlippedEvent::Flipped([0, 1, 2]));
    assert_eq!(game.glasses, [true, true, true, false]);
    assert_eq!(game.moves_made, 1);
    assert!(game.selected.is_empty(), "selection clears after a flip");
    assert_eq!(game.upright_count(), 3);
}

#[test]
fn clicking_selected_glass_deselects_it() {
    let mut game = WineGlassGame::new();
    game.toggle(0);
    assert!(game.is_selected(0));
    assert_eq!(game.toggle(0), FlippedEvent::Selected);
    assert!(!game.is_selected(0));
    assert_eq!(game.moves_made, 0);
    // Two other picks no longer complete a flip with stale state.
    game.toggle(1);
    game.toggle(2);
    assert_eq!(game.glasses, [false; 4]);
    assert_eq!(game.moves_made, 0);
}

#[test]
fn flipped_indices_are_reported_sorted() {
    let mut game = WineGlassGame::new();
    // Pick out of order: 3, 0, 1 -> flips glasses 0, 1, 3.
    game.toggle(3);
    game.toggle(0);
    let event = game.toggle(1);
    assert_eq!(event, FlippedEvent::Flipped([0, 1, 3]));
    assert_eq!(game.glasses, [true, true, false, true]);
}

#[test]
fn flipping_same_triple_twice_restores_start() {
    let mut game = WineGlassGame::new();
    turn(&mut game, [0, 1, 2]);
    turn(&mut game, [0, 1, 2]);
    assert_eq!(game.glasses, [false; 4]);
    assert_eq!(game.moves_made, 2);
    assert_eq!(game.state, GameState::Playing);
}

#[test]
fn optimal_four_move_solution() {
    // Leave each glass untouched exactly once, in turn.
    let mut game = WineGlassGame::new();
    turn(&mut game, [1, 2, 3]); // skip 0 -> down up up up
    assert_eq!(game.glasses, [false, true, true, true]);
    turn(&mut game, [0, 2, 3]); // skip 1 (glass 1 stays up)
    assert_eq!(game.glasses, [true, true, false, false]);
    turn(&mut game, [0, 1, 3]); // skip 2 (glass 2 stays down)
    assert_eq!(game.glasses, [false, false, false, true]);
    let event = turn(&mut game, [0, 1, 2]); // skip 3
    assert_eq!(event, FlippedEvent::Flipped([0, 1, 2]));
    assert_eq!(game.glasses, [true; 4]);
    assert_eq!(game.state, GameState::Solved);
    assert!(game.is_solved());
    assert_eq!(game.moves_made, OPTIMAL_MOVES);
    assert_eq!(game.upright_count(), GLASS_COUNT);
}

#[test]
fn no_solution_in_two_moves() {
    // Exhaustively check every pair of triples from the start: none
    // leaves all four glasses up (each glass needs an odd flip count,
    // impossible in two turns).
    let triples: Vec<[usize; 3]> = (0..4)
        .map(|skip| {
            let mut t = [0usize; 3];
            let mut k = 0;
            for i in 0..4 {
                if i != skip {
                    t[k] = i;
                    k += 1;
                }
            }
            t
        })
        .collect();

    for &a in &triples {
        for &b in &triples {
            let mut game = WineGlassGame::new();
            turn(&mut game, a);
            turn(&mut game, b);
            assert_eq!(game.state, GameState::Playing, "triples {a:?} then {b:?}");
        }
    }
}

#[test]
fn toggles_ignored_after_solved() {
    let mut game = WineGlassGame::from_glasses([true; 4]);
    assert_eq!(game.state, GameState::Solved);
    assert_eq!(game.toggle(0), FlippedEvent::Ignored);
    assert_eq!(game.glasses, [true; 4]);
    assert_eq!(game.moves_made, 0);
}

#[test]
fn out_of_range_toggle_ignored() {
    let mut game = WineGlassGame::new();
    assert_eq!(game.toggle(4), FlippedEvent::Ignored);
    assert_eq!(game.toggle(99), FlippedEvent::Ignored);
    assert!(game.selected.is_empty());
    assert_eq!(game.moves_made, 0);
}

#[test]
fn undo_restores_previous_orientation() {
    let mut game = WineGlassGame::new();
    turn(&mut game, [0, 1, 2]);
    turn(&mut game, [0, 2, 3]);
    assert_eq!(game.moves_made, 2);

    assert!(game.undo());
    assert_eq!(game.glasses, [true, true, true, false]);
    assert_eq!(game.moves_made, 1);

    assert!(game.undo());
    assert_eq!(game.glasses, [false; 4]);
    assert_eq!(game.moves_made, 0);

    assert!(!game.undo(), "no more history");
}

#[test]
fn undo_after_solving_returns_to_playing() {
    let mut game = WineGlassGame::new();
    turn(&mut game, [1, 2, 3]);
    turn(&mut game, [0, 2, 3]);
    turn(&mut game, [0, 1, 3]);
    turn(&mut game, [0, 1, 2]);
    assert_eq!(game.state, GameState::Solved);

    assert!(game.undo());
    assert_eq!(game.state, GameState::Playing);
    // Before the last turn only glass 3 (the skipped one) was up.
    assert_eq!(game.glasses, [false, false, false, true]);
    assert_eq!(game.moves_made, 3);
}

#[test]
fn clear_selection_drops_pending_picks() {
    let mut game = WineGlassGame::new();
    game.toggle(0);
    game.toggle(1);
    game.clear_selection();
    assert!(game.selected.is_empty());
    assert_eq!(game.glasses, [false; 4]);
}

#[test]
fn from_glasses_solved_position() {
    let game = WineGlassGame::from_glasses([true, true, true, true]);
    assert_eq!(game.state, GameState::Solved);
    assert_eq!(game.upright_count(), 4);
}

#[test]
fn six_move_solution_also_works() {
    // A longer (non-optimal) solution: repeat the optimal pattern's
    // first two turns then finish differently — every glass flipped
    // an odd number of times over six turns also wins.
    let mut game = WineGlassGame::new();
    turn(&mut game, [1, 2, 3]); // skip 0
    turn(&mut game, [1, 2, 3]); // skip 0 again (back to start)
    turn(&mut game, [1, 2, 3]); // skip 0
    turn(&mut game, [0, 2, 3]); // skip 1
    turn(&mut game, [0, 1, 3]); // skip 2
    turn(&mut game, [0, 1, 2]); // skip 3
    assert_eq!(game.state, GameState::Solved);
    assert_eq!(game.moves_made, 6);
}

#[test]
fn default_matches_new() {
    let game = WineGlassGame::default();
    assert_eq!(game.glasses, [false; 4]);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.moves_made, 0);
}

#[test]
fn display_shows_orientations_and_counts() {
    let game = WineGlassGame::from_glasses([true, false, true, false]);
    assert_eq!(
        game.to_string(),
        "Wine glasses [up, down, up, down] after 0 moves (2 upright)"
    );
}
