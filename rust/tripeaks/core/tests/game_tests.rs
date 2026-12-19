//! Integration tests for TriPeaks over hand-built positions.

use tripeaks_core::{Card, Location, Suit, TriPeaksConfig, TriPeaksGame};

fn card(suit: Suit, rank: u8) -> Card {
    Card::new(suit, rank)
}

/// Peak 0 cards: top=0, mid=1,2, lower=3,4,5.
fn fill_peak0(game: &mut TriPeaksGame) {
    for peak in game.peaks.iter_mut().take(6) {
        *peak = Some(card(Suit::Spades, 5));
    }
}

#[test]
fn new_game_deals_18_peaks_10_base_and_starts_waste() {
    let game = TriPeaksGame::new_game(TriPeaksConfig::default(), 42);
    assert_eq!(game.peaks.iter().filter(|s| s.is_some()).count(), 18);
    assert_eq!(game.base.iter().filter(|s| s.is_some()).count(), 10);
    assert_eq!(game.remaining(), 28);
    assert_eq!(game.waste.len(), 1);
    assert_eq!(game.stock.len(), 23);
    // Initially only base cards can be available.
    for index in 0..10 {
        assert!(game.is_available(Location::Base(index)));
    }
    assert!(!game.is_available(Location::Peak(3)));
}

#[test]
fn new_game_is_deterministic_for_a_seed() {
    let a = TriPeaksGame::new_game(TriPeaksConfig::default(), 7);
    let b = TriPeaksGame::new_game(TriPeaksConfig::default(), 7);
    assert_eq!(a.peaks, b.peaks);
    assert_eq!(a.base, b.base);
    assert_eq!(a.stock, b.stock);
}

#[test]
fn lower_peak_card_exposed_only_when_both_base_overlaps_gone() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    fill_peak0(&mut game);
    for slot in game.base.iter_mut() {
        *slot = Some(card(Suit::Hearts, 9));
    }
    // Lower-left (index 3) is covered by base 0 and 1.
    assert!(!game.is_available(Location::Peak(3)));
    game.base[0] = None;
    assert!(!game.is_available(Location::Peak(3)), "base 1 still covers");
    game.base[1] = None;
    assert!(game.is_available(Location::Peak(3)));
}

#[test]
fn peak_top_exposed_only_when_both_middle_cards_gone() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    fill_peak0(&mut game);
    game.base = [None; 10];
    // Lower cards exposed (no base), middle cards still covered
    // by lower cards, top covered by middle cards.
    assert!(!game.is_available(Location::Peak(1)));
    game.peaks[3] = None;
    game.peaks[4] = None;
    assert!(
        game.is_available(Location::Peak(1)),
        "middle-left uncovered"
    );
    assert!(
        !game.is_available(Location::Peak(0)),
        "middle-right remains"
    );
    game.peaks[5] = None;
    assert!(game.is_available(Location::Peak(2)));
    assert!(
        !game.is_available(Location::Peak(0)),
        "both mids remain present flag no: they are present"
    );
    game.peaks[1] = None;
    game.peaks[2] = None;
    assert!(game.is_available(Location::Peak(0)));
}

#[test]
fn adjacent_and_wrap_moves_to_waste() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    game.base[0] = Some(card(Suit::Hearts, 8));
    game.base[1] = Some(card(Suit::Clubs, 7));
    assert!(game.can_move_to_waste(Location::Base(0)), "8 on 7");
    assert!(!game.can_move_to_waste(Location::Base(1)), "7 on 7");
    assert!(game.move_to_waste(Location::Base(0)));
    assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 8)));
    assert_eq!(game.card_at(Location::Base(0)), None);

    let mut wrap = TriPeaksGame::empty(TriPeaksConfig::default());
    wrap.waste = vec![card(Suit::Spades, 1)];
    wrap.base[0] = Some(card(Suit::Hearts, 13));
    assert!(
        wrap.can_move_to_waste(Location::Base(0)),
        "King on Ace wraps"
    );
}

#[test]
fn covered_peak_card_cannot_move_even_if_rank_fits() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    fill_peak0(&mut game);
    game.peaks[3] = Some(card(Suit::Hearts, 8));
    for slot in game.base.iter_mut() {
        *slot = Some(card(Suit::Clubs, 2));
    }
    assert!(!game.can_move_to_waste(Location::Peak(3)));
    game.base[0] = None;
    game.base[1] = None;
    assert!(game.can_move_to_waste(Location::Peak(3)));
}

#[test]
fn draw_turns_stock_top_and_redeal_restores_when_allowed() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig {
        redeals_allowed: 1,
        ..TriPeaksConfig::default()
    });
    game.stock = vec![card(Suit::Clubs, 2), card(Suit::Spades, 3)];
    assert!(game.draw_from_stock());
    assert_eq!(game.waste_top(), Some(card(Suit::Spades, 3)));
    assert!(game.draw_from_stock());
    assert_eq!(game.waste_top(), Some(card(Suit::Clubs, 2)));
    assert!(game.can_redeal());
    assert!(game.draw_from_stock(), "empty stock redeals");
    assert_eq!(game.redeals_used, 1);
    // Flipping the waste block makes its bottom card (3) the new
    // stock top, so it draws first.
    assert!(game.draw_from_stock());
    assert_eq!(game.waste_top(), Some(card(Suit::Spades, 3)));
}

#[test]
fn undo_restores_a_move_and_win_when_tableau_cleared() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    game.base[0] = Some(card(Suit::Hearts, 8));
    assert!(game.move_to_waste(Location::Base(0)));
    assert!(game.is_won());
    assert!(game.undo());
    assert_eq!(game.remaining(), 1);
    assert!(!game.is_won());
}

#[test]
fn lost_when_no_moves_and_stock_exhausted() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    game.base[0] = Some(card(Suit::Hearts, 3));
    assert!(game.legal_moves().is_empty());
    assert!(game.is_lost());
    assert!(!game.has_legal_moves());
}
