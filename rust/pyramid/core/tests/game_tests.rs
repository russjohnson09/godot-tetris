//! Integration tests for Pyramid over hand-built positions.

use pyramid_core::{Card, Location, PyramidConfig, PyramidGame, Suit};

fn card(suit: Suit, rank: u8) -> Card {
    Card::new(suit, rank)
}

/// A game with a single bottom-row card at (6, 0).
fn one_bottom_game(c: Card) -> PyramidGame {
    let mut game = PyramidGame::empty(PyramidConfig::default());
    game.pyramid[6][0] = Some(c);
    game
}

#[test]
fn new_game_deals_28_pyramid_and_24_stock() {
    let game = PyramidGame::new_game(PyramidConfig::default(), 42);
    assert_eq!(game.pyramid_count(), 28);
    assert_eq!(game.stock.len(), 24);
    assert!(game.waste.is_empty());
    for (row, slots) in game.pyramid.iter().enumerate() {
        assert_eq!(slots.len(), row + 1);
    }
}

#[test]
fn new_game_is_deterministic_for_a_seed() {
    let a = PyramidGame::new_game(PyramidConfig::default(), 7);
    let b = PyramidGame::new_game(PyramidConfig::default(), 7);
    assert_eq!(a.pyramid, b.pyramid);
    assert_eq!(a.stock, b.stock);
}

#[test]
fn bottom_row_card_is_exposed_but_top_is_covered() {
    let mut game = PyramidGame::empty(PyramidConfig::default());
    game.pyramid[0][0] = Some(card(Suit::Spades, 5));
    game.pyramid[1][0] = Some(card(Suit::Hearts, 5));
    game.pyramid[1][1] = Some(card(Suit::Clubs, 5));
    assert!(game.is_exposed(1, 0));
    assert!(!game.is_exposed(0, 0));
    game.pyramid[1][0] = None;
    assert!(!game.is_exposed(0, 0), "one covering card remains");
    game.pyramid[1][1] = None;
    assert!(game.is_exposed(0, 0));
}

#[test]
fn king_removes_alone_but_not_when_covered() {
    let mut game = PyramidGame::empty(PyramidConfig::default());
    let top = Location::Pyramid { row: 0, col: 0 };
    game.pyramid[0][0] = Some(card(Suit::Spades, 13));
    game.pyramid[1][0] = Some(card(Suit::Hearts, 3));
    assert!(!game.remove_king(top), "covered King cannot be removed");
    game.pyramid[1][0] = None;
    assert!(game.is_available(top));
    assert!(game.remove_king(top));
    assert_eq!(game.card_at(top), None);
}

#[test]
fn pair_summing_to_13_removes_both() {
    let mut game = one_bottom_game(card(Suit::Hearts, 6));
    game.pyramid[6][1] = Some(card(Suit::Clubs, 7));
    let a = Location::Pyramid { row: 6, col: 0 };
    let b = Location::Pyramid { row: 6, col: 1 };
    assert!(game.can_remove_pair(a, b));
    assert!(
        !game.can_remove_pair(a, a),
        "a card cannot pair with itself"
    );
    assert!(game.remove_pair(a, b));
    assert!(game.is_won());
}

#[test]
fn pair_not_summing_to_13_is_rejected() {
    let mut game = one_bottom_game(card(Suit::Hearts, 6));
    game.pyramid[6][1] = Some(card(Suit::Clubs, 6));
    let a = Location::Pyramid { row: 6, col: 0 };
    let b = Location::Pyramid { row: 6, col: 1 };
    assert!(!game.remove_pair(a, b));
    assert_eq!(game.pyramid_count(), 2);
}

#[test]
fn waste_top_pairs_with_exposed_pyramid_card() {
    let mut game = one_bottom_game(card(Suit::Diamonds, 4));
    game.waste = vec![card(Suit::Spades, 9)];
    let a = Location::Pyramid { row: 6, col: 0 };
    assert!(game.can_remove_pair(a, Location::Waste));
    assert!(game.remove_pair(a, Location::Waste));
    assert!(game.waste.is_empty());
    assert!(game.is_won());
}

#[test]
fn draw_turns_stock_one_at_a_time_in_order() {
    let mut game = PyramidGame::empty(PyramidConfig::default());
    // Stock top is the last element.
    game.stock = vec![card(Suit::Clubs, 2), card(Suit::Spades, 3)];
    assert!(game.draw_from_stock());
    assert_eq!(game.waste, vec![card(Suit::Spades, 3)]);
    assert!(game.draw_from_stock());
    assert_eq!(game.waste.len(), 2);
    assert_eq!(game.card_at(Location::Waste), Some(card(Suit::Clubs, 2)));
    assert!(!game.draw_from_stock(), "no redeals allowed by default");
}

#[test]
fn redeal_restores_stock_order_when_allowed() {
    let mut game = PyramidGame::empty(PyramidConfig { redeals_allowed: 1 });
    game.pyramid[6][0] = Some(card(Suit::Hearts, 5));
    game.waste = vec![card(Suit::Clubs, 2), card(Suit::Spades, 3)];
    assert!(game.can_redeal());
    assert!(game.draw_from_stock(), "empty stock redeals the waste");
    assert_eq!(game.redeals_used, 1);
    assert!(game.waste.is_empty());
    // Physically flipping the waste block makes its bottom card (2)
    // the new stock top, so it draws first.
    assert!(game.draw_from_stock());
    assert_eq!(game.card_at(Location::Waste), Some(card(Suit::Clubs, 2)));
}

#[test]
fn undo_restores_removed_pair() {
    let mut game = one_bottom_game(card(Suit::Hearts, 6));
    game.pyramid[6][1] = Some(card(Suit::Clubs, 7));
    let a = Location::Pyramid { row: 6, col: 0 };
    let b = Location::Pyramid { row: 6, col: 1 };
    assert!(game.remove_pair(a, b));
    assert!(game.is_won());
    assert!(game.undo());
    assert_eq!(game.pyramid_count(), 2);
    assert!(!game.is_won());
}

#[test]
fn lost_when_no_moves_and_stock_exhausted() {
    // A lone covered non-King with no pair partner and empty stock.
    let mut game = PyramidGame::empty(PyramidConfig::default());
    game.pyramid[0][0] = Some(card(Suit::Spades, 5));
    game.pyramid[1][0] = Some(card(Suit::Hearts, 9));
    // Bottom row has a card summing to 4 with nothing (no 4): use
    // is_lost conditions directly: expose 9 but keep top covered.
    assert!(game.legal_moves().is_empty());
    assert!(game.is_lost());
    assert!(!game.has_legal_moves());
}
