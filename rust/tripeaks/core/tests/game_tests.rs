//! Integration tests for TriPeaks over hand-built positions.

use tripeaks_core::{
    BASE_CARDS, Card, Location, PEAK_CARDS, Suit, TriPeaksConfig, TriPeaksGame, new_deck,
    ranks_are_adjacent,
};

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

#[test]
fn new_from_deck_deals_peaks_base_then_stock_and_waste() {
    // An ordered deck is popped from the end: Clubs K..A fill the
    // peaks first, then Diamonds fill the base row.
    let game = TriPeaksGame::new_from_deck(TriPeaksConfig::default(), new_deck());
    assert_eq!(game.peaks[0], Some(card(Suit::Clubs, 13)));
    assert_eq!(game.peaks[12], Some(card(Suit::Clubs, 1)));
    assert_eq!(game.peaks[13], Some(card(Suit::Diamonds, 13)));
    assert_eq!(game.base[0], Some(card(Suit::Diamonds, 8)));
    assert_eq!(game.base[9], Some(card(Suit::Hearts, 12)));
    assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 11)));
    assert_eq!(game.stock.len(), 23);
}

#[test]
fn card_at_out_of_range_location_returns_none() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    game.peaks[0] = Some(card(Suit::Spades, 5));
    assert_eq!(game.card_at(Location::Peak(PEAK_CARDS)), None);
    assert_eq!(game.card_at(Location::Base(BASE_CARDS)), None);
    assert_eq!(game.card_at(Location::Peak(0)), Some(card(Suit::Spades, 5)));
}

#[test]
fn ranks_are_adjacent_respects_the_wrap_config() {
    assert!(ranks_are_adjacent(7, 8, false));
    assert!(ranks_are_adjacent(8, 7, false));
    assert!(!ranks_are_adjacent(7, 7, true));
    assert!(!ranks_are_adjacent(7, 9, true));
    assert!(ranks_are_adjacent(1, 13, true), "Ace/King wrap");
    assert!(ranks_are_adjacent(13, 1, true), "King/Ace wrap");
    assert!(!ranks_are_adjacent(1, 13, false), "no wrap configured");
}

#[test]
fn move_to_waste_takes_an_exposed_peak_card() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    // Peak index 15 is peak 2's lower-left card; in an empty layout its
    // base coverers (6, 7) are already gone, so it is exposed.
    game.peaks[15] = Some(card(Suit::Hearts, 8));
    assert!(game.is_available(Location::Peak(15)));
    assert!(game.move_to_waste(Location::Peak(15)));
    assert_eq!(game.card_at(Location::Peak(15)), None);
    assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 8)));
    assert_eq!(game.moves_made, 1);
}

#[test]
fn legal_moves_lists_base_and_exposed_peak_cards() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    game.waste = vec![card(Suit::Spades, 7)];
    game.base[0] = Some(card(Suit::Hearts, 8));
    // Peak index 16 is peak 2's lower-middle card, covered by base 7
    // and 8 (absent here), and its 6 is one rank under the waste 7.
    game.peaks[16] = Some(card(Suit::Clubs, 6));
    // A covered peak card with a fitting rank must not be listed.
    game.peaks[0] = Some(card(Suit::Diamonds, 8));
    game.peaks[1] = Some(card(Suit::Diamonds, 2));
    game.peaks[2] = Some(card(Suit::Diamonds, 3));

    let moves = game.legal_moves();
    assert!(moves.contains(&Location::Base(0)));
    assert!(moves.contains(&Location::Peak(16)));
    assert!(!moves.contains(&Location::Peak(0)), "still covered");
    assert_eq!(moves.len(), 2);
}

#[test]
fn undo_with_no_history_returns_false() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    assert!(!game.undo());
}

#[test]
fn redeal_needs_empty_stock_and_remaining_redeals() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig {
        redeals_allowed: 1,
        ..TriPeaksConfig::default()
    });
    game.stock = vec![card(Suit::Clubs, 2)];
    game.waste = vec![card(Suit::Spades, 7)];
    assert!(!game.redeal(), "cannot redeal while the stock has cards");

    game.stock.clear();
    assert!(game.redeal());
    assert_eq!(game.redeals_used, 1);
    assert!(!game.can_redeal(), "the single redeal is spent");
    assert!(!game.redeal());
}

#[test]
fn an_available_redeal_keeps_the_game_alive() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig {
        redeals_allowed: 1,
        ..TriPeaksConfig::default()
    });
    game.waste = vec![card(Suit::Spades, 7)];
    game.base[0] = Some(card(Suit::Hearts, 3));
    assert!(!game.is_lost(), "a redeal is still available");
    assert!(game.has_legal_moves());

    game.redeals_used = 1;
    assert!(game.is_lost(), "no moves and no redeal left");
}

#[test]
fn right_peak_lower_cards_check_their_own_base_coverers() {
    let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
    for slot in game.peaks.iter_mut() {
        *slot = Some(card(Suit::Spades, 5));
    }
    for slot in game.base.iter_mut() {
        *slot = Some(card(Suit::Hearts, 9));
    }
    // Peak index 17 is peak 2's lower-right card, covered by base 8 and 9.
    assert!(!game.is_peak_exposed(17));
    game.base[8] = None;
    assert!(!game.is_peak_exposed(17), "base 9 still covers");
    game.base[9] = None;
    assert!(game.is_peak_exposed(17));
}

#[test]
fn card_and_suit_labels() {
    assert_eq!(card(Suit::Spades, 1).rank_label(), "A");
    assert_eq!(card(Suit::Spades, 1).label(), "AS");
    assert_eq!(card(Suit::Clubs, 10).label(), "10C");
    assert_eq!(card(Suit::Hearts, 12).rank_label(), "Q");
    assert!(card(Suit::Hearts, 13).is_king());
    assert!(!card(Suit::Hearts, 12).is_king());
    assert_eq!(Suit::Diamonds.index(), 2);
    assert_eq!(Suit::Hearts.letter(), 'H');
    assert_eq!(Suit::Clubs.name(), "Clubs");
}
