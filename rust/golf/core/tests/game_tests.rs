//! Integration tests for Golf over hand-built positions.

use golf_core::{Card, GolfConfig, GolfGame, Suit, new_deck_with_max_rank};

fn card(suit: Suit, rank: u8) -> Card {
    Card::new(suit, rank)
}

#[test]
fn new_game_deals_four_piles_of_seven_and_starts_waste() {
    let game = GolfGame::new_game(GolfConfig::default(), 42);
    for pile in &game.tableau {
        assert_eq!(pile.len(), 7);
    }
    assert_eq!(game.score(), 28);
    assert_eq!(game.waste.len(), 1);
    assert_eq!(game.stock.len(), 23);
}

#[test]
fn new_game_is_deterministic_for_a_seed() {
    let a = GolfGame::new_game(GolfConfig::default(), 7);
    let b = GolfGame::new_game(GolfConfig::default(), 7);
    assert_eq!(a.tableau, b.tableau);
    assert_eq!(a.stock, b.stock);
    assert_eq!(a.waste, b.waste);
}

#[test]
fn adjacent_rank_moves_to_waste_but_same_rank_does_not() {
    let mut game = GolfGame::empty(GolfConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    game.tableau[0] = vec![card(Suit::Hearts, 8)];
    game.tableau[1] = vec![card(Suit::Clubs, 7)];
    game.tableau[2] = vec![card(Suit::Diamonds, 6)];
    assert!(game.can_move_to_waste(0), "8 on 7");
    assert!(!game.can_move_to_waste(1), "7 on 7 is not one rank away");
    assert!(game.can_move_to_waste(2), "6 on 7");
    assert!(game.move_to_waste(0));
    assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 8)));
    assert_eq!(game.tableau_top(0), None);
    assert_eq!(game.score(), 2);
}

#[test]
fn ace_and_king_wrap_around_when_enabled() {
    let mut game = GolfGame::empty(GolfConfig::default());
    game.waste = vec![card(Suit::Spades, 1)];
    game.tableau[0] = vec![card(Suit::Hearts, 13)];
    assert!(game.can_move_to_waste(0), "King on Ace wraps");
    assert!(game.move_to_waste(0));
    assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 13)));

    let mut strict = GolfGame::empty(GolfConfig {
        wrap_around: false,
        ..GolfConfig::default()
    });
    strict.waste = vec![card(Suit::Spades, 1)];
    strict.tableau[0] = vec![card(Suit::Hearts, 13)];
    assert!(!strict.can_move_to_waste(0), "no wrap when disabled");
}

#[test]
fn only_the_pile_top_moves() {
    let mut game = GolfGame::empty(GolfConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    // 8 is buried under a 3: only the 3 (top) is playable, and it
    // is not adjacent to 7.
    game.tableau[0] = vec![card(Suit::Hearts, 8), card(Suit::Clubs, 3)];
    assert!(!game.can_move_to_waste(0));
    assert!(!game.move_to_waste(0));
    assert_eq!(game.tableau_top(0), Some(card(Suit::Clubs, 3)));
}

#[test]
fn draw_turns_stock_top_to_waste() {
    let mut game = GolfGame::empty(GolfConfig::default());
    game.stock = vec![card(Suit::Clubs, 2), card(Suit::Spades, 3)];
    assert!(game.draw_from_stock());
    assert_eq!(game.waste_top(), Some(card(Suit::Spades, 3)));
    assert!(game.draw_from_stock());
    assert_eq!(game.waste_top(), Some(card(Suit::Clubs, 2)));
    assert!(!game.draw_from_stock(), "no redeals allowed by default");
}

#[test]
fn redeal_restores_stock_when_allowed() {
    let mut game = GolfGame::empty(GolfConfig {
        redeals_allowed: 1,
        ..GolfConfig::default()
    });
    game.tableau[0] = vec![card(Suit::Hearts, 5)];
    game.waste = vec![card(Suit::Clubs, 2), card(Suit::Spades, 3)];
    assert!(game.can_redeal());
    assert!(game.draw_from_stock(), "empty stock redeals the waste");
    assert_eq!(game.redeals_used, 1);
    assert!(game.waste.is_empty());
    assert!(game.draw_from_stock());
    assert_eq!(game.waste_top(), Some(card(Suit::Clubs, 2)));
}

#[test]
fn undo_restores_a_move() {
    let mut game = GolfGame::empty(GolfConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    game.tableau[0] = vec![card(Suit::Hearts, 8)];
    assert!(game.move_to_waste(0));
    assert_eq!(game.score(), 0);
    assert!(game.undo());
    assert_eq!(game.score(), 1);
    assert_eq!(game.waste_top(), Some(card(Suit::Spades, 7)));
}

#[test]
fn won_when_tableau_empty_and_lost_when_stuck() {
    let mut game = GolfGame::empty(GolfConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    game.tableau[0] = vec![card(Suit::Hearts, 8)];
    assert!(game.move_to_waste(0));
    assert!(game.is_won());
    assert_eq!(game.score(), 0);

    let mut stuck = GolfGame::empty(GolfConfig::default());
    stuck.waste = vec![card(Suit::Spades, 7)];
    stuck.tableau[0] = vec![card(Suit::Hearts, 3)];
    assert!(stuck.legal_moves().is_empty());
    assert!(stuck.is_lost());
    assert!(!stuck.has_legal_moves());
}

#[test]
fn kid_deck_has_no_face_cards() {
    let deck = new_deck_with_max_rank(10);
    assert_eq!(deck.len(), 40);
    assert!(deck.iter().all(|c| !c.is_face_card()));
    assert!(deck.iter().all(|c| c.rank <= 10));
}

#[test]
fn kid_game_deals_the_same_layout_from_a_40_card_deck() {
    let game = GolfGame::new_game(GolfConfig::kid_friendly(), 42);
    for pile in &game.tableau {
        assert_eq!(pile.len(), 7);
    }
    assert_eq!(game.score(), 28);
    assert_eq!(game.waste.len(), 1);
    assert_eq!(game.stock.len(), 11, "40 - 28 dealt - 1 waste");
    let dealt: Vec<Card> = game
        .tableau
        .iter()
        .flatten()
        .copied()
        .chain(game.stock.iter().copied())
        .chain(game.waste.iter().copied())
        .collect();
    assert!(dealt.iter().all(|c| !c.is_face_card()));
}

#[test]
fn kid_ace_and_ten_wrap_around() {
    let mut game = GolfGame::empty(GolfConfig::kid_friendly());
    game.waste = vec![card(Suit::Spades, 10)];
    game.tableau[0] = vec![card(Suit::Hearts, 1)];
    assert!(game.can_move_to_waste(0), "Ace on Ten wraps in kid games");
    assert!(game.move_to_waste(0));
    assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 1)));

    game.waste = vec![card(Suit::Spades, 1)];
    game.tableau[1] = vec![card(Suit::Clubs, 10)];
    assert!(game.can_move_to_waste(1), "Ten on Ace wraps in kid games");
}
