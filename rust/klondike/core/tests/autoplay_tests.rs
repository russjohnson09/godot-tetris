//! Integration tests for the greedy autoplay AI. Positions are built
//! by hand with `empty` games so each behaviour is exercised in
//! isolation, plus seeded full games for termination guarantees.

use klondike_core::{
    Autoplay, AutoplayMove, Card, GameConfig, KlondikeGame, Source, Suit, apply_move, autoplay,
};

fn card(suit: Suit, rank: u8) -> Card {
    Card::new(suit, rank, true)
}

fn face_down(suit: Suit, rank: u8) -> Card {
    Card::new(suit, rank, false)
}

/// Foundations with Ace..=12 of every suit (48 cards up).
fn foundations_to_queens(game: &mut KlondikeGame) {
    for suit in Suit::ALL {
        game.foundations[suit.index()] = (1..=12).map(|rank| card(suit, rank)).collect();
    }
}

#[test]
fn ai_plays_the_last_card_to_win() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    // 51 cards up: three foundations complete, spades missing only the king.
    for suit in Suit::ALL {
        let top = if suit == Suit::Spades { 12 } else { 13 };
        game.foundations[suit.index()] = (1..=top).map(|rank| card(suit, rank)).collect();
    }
    game.tableau[0] = vec![card(Suit::Spades, 13)];
    assert_eq!(game.foundation_count(), 51);
    let report = autoplay(&mut game, 10);
    assert!(report.won);
    assert_eq!(report.moves, 1);
    assert_eq!(game.foundation_count(), 52);
    assert!(game.is_won());
}

#[test]
fn ai_wins_the_debug_one_move_position_in_one_move() {
    let mut game = KlondikeGame::debug_one_move_from_win(GameConfig::default());
    let report = autoplay(&mut game, 10);
    assert!(report.won);
    assert_eq!(report.moves, 1);
    assert!(!report.hit_step_limit);
    assert!(game.is_won());
}

#[test]
fn ai_finishes_a_fully_revealed_endgame() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    foundations_to_queens(&mut game);
    game.tableau[0] = vec![card(Suit::Spades, 13)];
    game.tableau[1] = vec![card(Suit::Hearts, 13)];
    game.tableau[2] = vec![card(Suit::Diamonds, 13), card(Suit::Clubs, 13)];
    let report = autoplay(&mut game, 100);
    assert!(report.won);
    assert_eq!(report.moves, 4);
    assert!(!report.hit_step_limit);
}

#[test]
fn ai_reveals_a_face_down_card_by_moving_the_run_above_it() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.tableau[0] = vec![
        face_down(Suit::Clubs, 9),
        card(Suit::Hearts, 8),
        card(Suit::Spades, 7),
    ];
    game.tableau[1] = vec![card(Suit::Spades, 9)];
    // The very first move must be the reveal: the 8H7S run onto the 9S.
    let mut ai = Autoplay::new();
    let Some(first) = ai.next_move(&game) else {
        unreachable!("a move exists")
    };
    assert_eq!(
        first,
        AutoplayMove::ToTableau {
            source: Source::Tableau { pile: 0, start: 1 },
            dest: 1,
        }
    );
    assert!(apply_move(&mut game, first));
    assert!(game.tableau[0][0].face_up, "exposed card flips");
    assert_eq!(game.tableau[1].len(), 3, "run moved onto the 9 of spades");
    // Playing on from there terminates without winning.
    let report = ai.play(&mut game, 100);
    assert!(!report.won);
    assert!(!report.hit_step_limit);
}

#[test]
fn ai_places_the_waste_card_on_the_tableau() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.waste = vec![card(Suit::Hearts, 7)];
    game.tableau[0] = vec![card(Suit::Spades, 8)];
    let report = autoplay(&mut game, 100);
    assert!(game.waste.is_empty());
    assert_eq!(game.tableau[0].len(), 2);
    assert_eq!(game.tableau[0][1].rank, 7);
    assert!(!report.won);
}

#[test]
fn ai_draws_through_the_stock_until_a_card_is_playable() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    // Stock top (last element) draws first: 2C comes up after one draw
    // and can land on the 3H.
    game.stock = vec![face_down(Suit::Clubs, 2), face_down(Suit::Diamonds, 9)];
    game.tableau[0] = vec![card(Suit::Hearts, 3)];
    let report = autoplay(&mut game, 100);
    assert_eq!(game.tableau[0].len(), 2);
    assert_eq!(game.tableau[0][1].label(), "2C");
    assert!(!report.hit_step_limit);
}

#[test]
fn ai_never_relocates_a_whole_pile_into_an_empty_column() {
    // Manual play allows moving a lone King between empty columns, but
    // it changes nothing — the AI must not spend moves on it.
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.tableau[0] = vec![card(Suit::Spades, 13)];
    let report = autoplay(&mut game, 100);
    assert_eq!(report.moves, 0);
    assert!(!report.won);
    assert!(!report.hit_step_limit);
    assert!(game.is_lost());
}

#[test]
fn ai_stops_immediately_on_a_dead_position() {
    let config = GameConfig {
        pass_limit: Some(0),
        ..GameConfig::default()
    };
    let mut game = KlondikeGame::empty(config);
    game.tableau[0] = vec![card(Suit::Spades, 2)];
    game.waste = vec![card(Suit::Hearts, 2)];
    assert!(game.is_lost());
    let report = autoplay(&mut game, 100);
    assert_eq!(report.moves, 0);
    assert!(!report.won);
    assert!(!report.hit_step_limit);
}

#[test]
fn ai_detects_stock_redeal_cycles_instead_of_looping() {
    // Nothing is ever playable; with unlimited passes the AI would
    // draw/redeal forever if it did not remember visited positions.
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.stock = vec![face_down(Suit::Clubs, 5), face_down(Suit::Clubs, 6)];
    game.tableau[0] = vec![card(Suit::Spades, 2)];
    let report = autoplay(&mut game, 1000);
    assert!(!report.won);
    assert!(
        !report.hit_step_limit,
        "cycle detected after {} moves",
        report.moves
    );
    assert!(report.moves < 1000);
}

#[test]
fn ai_respects_the_step_budget() {
    let mut game = KlondikeGame::new_game(GameConfig::default(), 42);
    let report = autoplay(&mut game, 3);
    assert_eq!(report.moves, 3);
    assert!(report.hit_step_limit);
    assert!(!report.won);
}

#[test]
fn manual_stepping_matches_play() {
    // Drive the reveal position one move at a time via next_move and
    // apply_move; it must reach the same end position as play().
    let build = || {
        let mut game = KlondikeGame::empty(GameConfig::default());
        game.tableau[0] = vec![
            face_down(Suit::Clubs, 9),
            card(Suit::Hearts, 8),
            card(Suit::Spades, 7),
        ];
        game.tableau[1] = vec![card(Suit::Spades, 9)];
        game
    };
    let mut stepped = build();
    let mut ai = Autoplay::new();
    while let Some(mv) = ai.next_move(&stepped) {
        assert!(apply_move(&mut stepped, mv), "AI move {mv:?} must be legal");
    }
    let mut played = build();
    autoplay(&mut played, 100);
    assert_eq!(stepped.tableau, played.tableau);
    assert_eq!(stepped.foundation_count(), played.foundation_count());
}

#[test]
fn seeded_games_terminate_and_are_deterministic() {
    for seed in [1_u64, 42, 12345, 987_654_321] {
        let mut first = KlondikeGame::new_game(GameConfig::default(), seed);
        let report_a = autoplay(&mut first, 100_000);
        assert!(
            !report_a.hit_step_limit,
            "seed {seed} must terminate (won or stuck) within budget"
        );
        assert_eq!(report_a.won, first.is_won(), "seed {seed}");

        let mut second = KlondikeGame::new_game(GameConfig::default(), seed);
        let report_b = autoplay(&mut second, 100_000);
        assert_eq!(report_a, report_b, "seed {seed} must be deterministic");
        assert_eq!(first.tableau, second.tableau, "seed {seed}");
        assert_eq!(first.stock, second.stock, "seed {seed}");
    }
}

#[test]
fn test_is_winnable_debug_position() {
    let game = KlondikeGame::debug_one_move_from_win(GameConfig::default());
    assert!(klondike_core::is_winnable(&game));
}

#[test]
fn test_is_winnable_dead_position() {
    let config = GameConfig {
        pass_limit: Some(0),
        ..GameConfig::default()
    };
    let mut game = KlondikeGame::empty(config);
    game.tableau[0] = vec![card(Suit::Spades, 2)];
    game.waste = vec![card(Suit::Hearts, 2)];
    assert!(!klondike_core::is_winnable(&game));
}
