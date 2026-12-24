//! Tests for the `lonelybot`-backed exact solver (`solver` module).

use klondike_core::apply_move;
use klondike_core::game::{GameConfig, KlondikeGame};
use klondike_core::solver::{SolveStatus, solve_line, solve_line_with_budget};

/// Seed 5907 is a known easy deal (see EASY_SEEDS.MD): the greedy
/// autoplay wins it, so the exact solver must too.
const EASY_SEED: u64 = 5907;

#[test]
fn solved_line_wins_the_deal_when_applied() {
    // The engine assumes foundation retreat is allowed, so give the
    // game that rule for a clean end-to-end win.
    let config = GameConfig {
        allow_foundation_retreat: true,
        ..GameConfig::default()
    };
    let mut game = KlondikeGame::new_game(config, EASY_SEED);
    let line = solve_line(&game);
    assert_eq!(line.status, SolveStatus::Solved);
    assert!(!line.moves.is_empty());

    for mv in &line.moves {
        assert!(
            apply_move(&mut game, *mv),
            "solver move {mv:?} was rejected by the core rules"
        );
    }
    assert!(game.is_won());
}

#[test]
fn default_rules_return_a_valid_prefix_at_worst() {
    // With retreat disabled the engine may still emit retreat moves;
    // the returned prefix must always be legal under our rules.
    let mut game = KlondikeGame::new_game(GameConfig::default(), EASY_SEED);
    let line = solve_line(&game);
    assert!(
        matches!(
            line.status,
            SolveStatus::Solved | SolveStatus::Diverged | SolveStatus::Unsolvable
        ),
        "unexpected status {:?}",
        line.status
    );
    for mv in &line.moves {
        assert!(apply_move(&mut game, *mv));
    }
}

#[test]
fn unsupported_for_positions_without_a_deal() {
    let game = KlondikeGame::empty(GameConfig::default());
    assert_eq!(solve_line(&game).status, SolveStatus::Unsupported);

    let mut debug = KlondikeGame::debug_one_move_from_win(GameConfig::default());
    assert_eq!(solve_line(&debug).status, SolveStatus::Unsupported);
    debug.draw_from_stock();
    assert_eq!(solve_line(&debug).status, SolveStatus::Unsupported);
}

#[test]
fn tiny_budget_terminates() {
    let game = KlondikeGame::new_game(GameConfig::default(), EASY_SEED);
    let line = solve_line_with_budget(&game, 1);
    assert!(
        matches!(
            line.status,
            SolveStatus::Terminated | SolveStatus::Solved | SolveStatus::Unsolvable
        ),
        "unexpected status {:?}",
        line.status
    );
}
