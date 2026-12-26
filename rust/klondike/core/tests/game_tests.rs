//! Integration tests for the Klondike core rules. Positions are built
//! by hand with `empty` games so each rule is exercised in isolation.

use klondike_core::shuffle::new_deck;
use klondike_core::{
    Card, GameConfig, KlondikeGame, Source, Suit, can_place_on_foundation, can_place_on_tableau,
};

fn card(suit: Suit, rank: u8) -> Card {
    Card::new(suit, rank, true)
}

fn face_down(suit: Suit, rank: u8) -> Card {
    Card::new(suit, rank, false)
}

#[test]
fn deal_has_expected_pile_sizes_and_stock() {
    let game = KlondikeGame::new_from_deck(GameConfig::default(), new_deck());
    for (i, pile) in game.tableau.iter().enumerate() {
        assert_eq!(pile.len(), i + 1, "pile {i}");
        assert!(
            pile[..pile.len() - 1].iter().all(|c| !c.face_up),
            "pile {i}"
        );
        let Some(card) = pile.last() else {
            unreachable!("non-empty")
        };
        assert!(card.face_up, "pile {i}");
    }
    assert_eq!(game.stock.len(), 24);
    assert!(game.stock.iter().all(|c| !c.face_up));
    assert_eq!(game.foundation_count(), 0);
}

#[test]
fn seeded_games_are_reproducible() {
    let a = KlondikeGame::new_game(GameConfig::default(), 42);
    let b = KlondikeGame::new_game(GameConfig::default(), 42);
    assert_eq!(a.tableau, b.tableau);
    assert_eq!(a.stock, b.stock);
    let c = KlondikeGame::new_game(GameConfig::default(), 43);
    assert_ne!(a.tableau, c.tableau);
}

#[test]
fn tableau_placement_alternates_color_and_descends() {
    let seven_hearts = card(Suit::Hearts, 7);
    assert!(can_place_on_tableau(seven_hearts, &[card(Suit::Spades, 8)]));
    assert!(can_place_on_tableau(seven_hearts, &[card(Suit::Clubs, 8)]));
    assert!(!can_place_on_tableau(
        seven_hearts,
        &[card(Suit::Hearts, 8)]
    ));
    assert!(!can_place_on_tableau(
        seven_hearts,
        &[card(Suit::Spades, 9)]
    ));
    assert!(!can_place_on_tableau(
        seven_hearts,
        &[card(Suit::Spades, 6)]
    ));
    assert!(!can_place_on_tableau(
        seven_hearts,
        &[face_down(Suit::Spades, 8)]
    ));
}

#[test]
fn only_kings_may_start_an_empty_tableau_pile() {
    assert!(can_place_on_tableau(card(Suit::Spades, 13), &[]));
    assert!(!can_place_on_tableau(card(Suit::Spades, 12), &[]));
    assert!(!can_place_on_tableau(card(Suit::Spades, 1), &[]));
}

#[test]
fn ace_cannot_be_placed_on_king() {
    // In Klondike tableau: build DOWN (K -> Q -> J -> ... -> A), alternating colors
    // So Ace goes on 2, NOT on King. King goes on empty.
    let ace_spades = card(Suit::Spades, 1); // black
    let ace_hearts = card(Suit::Hearts, 1); // red
    let king_hearts = card(Suit::Hearts, 13); // red
    let king_spades = card(Suit::Spades, 13); // black
    let two_clubs = card(Suit::Clubs, 2); // black
    let two_diamonds = card(Suit::Diamonds, 2); // red
    let queen_spades = card(Suit::Spades, 12); // black - can go on red King
    let queen_hearts = card(Suit::Hearts, 12); // red - can go on black King

    // Ace on King of opposite color: still needs rank match, Ace needs 2
    assert!(
        !can_place_on_tableau(ace_spades, &[king_hearts]),
        "Ace should not be placeable on King"
    );
    assert!(
        !can_place_on_tableau(ace_hearts, &[king_spades]),
        "Ace should not be placeable on King"
    );

    // Queen on King of opposite color: Queen needs King rank (13) == Queen rank (12) + 1 => 13 == 13 TRUE, and opposite colors
    assert!(
        can_place_on_tableau(queen_spades, &[king_hearts]),
        "Queen of Spades (black) should be placeable on King of Hearts (red)"
    );
    assert!(
        can_place_on_tableau(queen_hearts, &[king_spades]),
        "Queen of Hearts (red) should be placeable on King of Spades (black)"
    );

    // 2 on 3 of opposite color
    assert!(
        can_place_on_tableau(two_clubs, &[card(Suit::Hearts, 3)]),
        "2 of Clubs (black) should be placeable on 3 of Hearts (red)"
    );
    assert!(
        can_place_on_tableau(two_diamonds, &[card(Suit::Spades, 3)]),
        "2 of Diamonds (red) should be placeable on 3 of Spades (black)"
    );

    // King on empty pile
    assert!(
        can_place_on_tableau(card(Suit::Spades, 13), &[]),
        "King should be placeable on empty pile"
    );
}

#[test]
fn foundation_placement_needs_ace_then_ascending_suit() {
    assert!(can_place_on_foundation(card(Suit::Hearts, 1), &[]));
    assert!(!can_place_on_foundation(card(Suit::Hearts, 2), &[]));
    let pile = [card(Suit::Hearts, 1), card(Suit::Hearts, 2)];
    assert!(can_place_on_foundation(card(Suit::Hearts, 3), &pile));
    assert!(!can_place_on_foundation(card(Suit::Diamonds, 3), &pile));
    assert!(!can_place_on_foundation(card(Suit::Hearts, 4), &pile));
}

#[test]
fn moving_a_tableau_run_flips_the_exposed_card() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.tableau[0] = vec![
        face_down(Suit::Clubs, 9),
        card(Suit::Hearts, 8),
        card(Suit::Spades, 7),
    ];
    game.tableau[1] = vec![card(Suit::Clubs, 9)];
    assert!(game.move_to_tableau(Source::Tableau { pile: 0, start: 1 }, 1));
    assert_eq!(game.tableau[0].len(), 1);
    assert!(game.tableau[0][0].face_up, "exposed card flips");
    assert_eq!(game.tableau[1].len(), 3);
}

#[test]
fn invalid_sequence_cannot_move_as_a_unit() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    // 8H on 7S breaks the descending alternating run.
    game.tableau[0] = vec![card(Suit::Spades, 7), card(Suit::Hearts, 8)];
    game.tableau[1] = vec![card(Suit::Clubs, 9)];
    assert!(!game.move_to_tableau(Source::Tableau { pile: 0, start: 0 }, 1));
    // Face-down cards in the run are not movable either.
    game.tableau[0] = vec![face_down(Suit::Spades, 8), card(Suit::Hearts, 7)];
    assert!(!game.move_to_tableau(Source::Tableau { pile: 0, start: 0 }, 1));
}

#[test]
fn king_run_moves_into_an_empty_pile_including_whole_pile_relocation() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.tableau[0] = vec![
        card(Suit::Spades, 4),
        card(Suit::Hearts, 13),
        card(Suit::Clubs, 12),
    ];
    assert!(game.move_to_tableau(Source::Tableau { pile: 0, start: 1 }, 1));
    assert_eq!(game.tableau[1].len(), 2);
    // Moving the whole remaining pile (a King) to another empty pile is
    // legal per the rules even though the position is unchanged.
    assert!(game.move_to_tableau(Source::Tableau { pile: 1, start: 0 }, 2));
    assert_eq!(game.tableau[2].len(), 2);
    assert!(game.tableau[1].is_empty());
}

#[test]
fn whole_pile_relocation_does_not_count_as_a_remaining_action() {
    // A lone King can shuffle between empty columns forever, but that
    // must not keep the game alive: with nothing else to do the
    // position is still lost.
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.tableau[0] = vec![card(Suit::Spades, 13)];
    assert!(game.move_to_tableau(Source::Tableau { pile: 0, start: 0 }, 1));
    assert!(!game.has_legal_moves());
    assert!(game.is_lost());
}

#[test]
fn waste_card_moves_to_foundation_and_tableau() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.waste = vec![card(Suit::Diamonds, 3), card(Suit::Hearts, 1)];
    assert!(game.move_to_foundation(Source::Waste));
    assert_eq!(game.foundation_count(), 1);
    game.tableau[0] = vec![card(Suit::Clubs, 4)];
    assert!(game.move_to_tableau(Source::Waste, 0));
    assert!(game.waste.is_empty());
}

#[test]
fn tableau_top_moves_to_foundation() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.tableau[2] = vec![face_down(Suit::Spades, 5), card(Suit::Spades, 1)];
    assert!(game.move_to_foundation(Source::Tableau { pile: 2, start: 1 }));
    assert!(game.tableau[2][0].face_up, "exposed card flips");
    assert_eq!(game.foundation_count(), 1);
}

#[test]
fn foundation_retreat_requires_the_config_flag() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.foundations[Suit::Hearts.index()] = vec![card(Suit::Hearts, 1), card(Suit::Hearts, 2)];
    game.tableau[0] = vec![card(Suit::Spades, 3)];
    assert!(
        !game.move_to_tableau(Source::Foundation(1), 0),
        "retreat off by default"
    );
    game.config.allow_foundation_retreat = true;
    assert!(game.move_to_tableau(Source::Foundation(1), 0));
    assert_eq!(game.foundations[1].len(), 1);
}

#[test]
fn draw_one_turns_cards_one_at_a_time() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.stock = vec![face_down(Suit::Clubs, 2), face_down(Suit::Clubs, 3)];
    assert!(game.draw_from_stock());
    assert_eq!(game.stock.len(), 1);
    assert_eq!(game.waste.len(), 1);
    assert!(game.waste[0].face_up);
    assert_eq!(game.waste[0].rank, 3, "stock top draws first");
}

#[test]
fn draw_three_turns_packets_and_the_last_card_is_on_top() {
    let config = GameConfig {
        draw_count: 3,
        ..GameConfig::default()
    };
    let mut game = KlondikeGame::empty(config);
    game.stock = vec![
        face_down(Suit::Clubs, 2),
        face_down(Suit::Clubs, 3),
        face_down(Suit::Clubs, 4),
        face_down(Suit::Clubs, 5),
    ];
    assert!(game.draw_from_stock());
    assert_eq!(game.waste.len(), 3);
    let Some(top) = game.waste.last() else {
        unreachable!("top")
    };
    assert_eq!(top.rank, 3);
    // Short final packet turns what remains.
    assert!(game.draw_from_stock());
    assert_eq!(game.waste.len(), 4);
    let Some(top) = game.waste.last() else {
        unreachable!("top")
    };
    assert_eq!(top.rank, 2);
}

#[test]
fn redeal_restores_the_stock_in_original_order() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.stock = vec![face_down(Suit::Clubs, 2), face_down(Suit::Clubs, 3)];
    assert!(game.draw_from_stock());
    assert!(game.draw_from_stock());
    assert!(game.stock.is_empty());
    assert!(game.redeal());
    assert_eq!(game.passes_used, 1);
    assert!(game.stock.iter().all(|c| !c.face_up));
    assert!(game.draw_from_stock());
    assert_eq!(
        game.waste[0].rank, 3,
        "first drawn after redeal matches first pass"
    );
}

#[test]
fn pass_limit_blocks_further_redeals() {
    let config = GameConfig {
        pass_limit: Some(1),
        ..GameConfig::default()
    };
    let mut game = KlondikeGame::empty(config);
    game.waste = vec![card(Suit::Clubs, 2)];
    assert!(game.can_redeal());
    assert!(game.redeal());
    assert!(game.draw_from_stock());
    assert!(!game.can_redeal(), "the single redeal is spent");
    assert!(!game.draw_from_stock());
}

#[test]
fn undo_restores_the_previous_state() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.waste = vec![card(Suit::Hearts, 1)];
    assert!(game.move_to_foundation(Source::Waste));
    assert_eq!(game.foundation_count(), 1);
    assert!(game.undo());
    assert_eq!(game.foundation_count(), 0);
    assert_eq!(game.waste.len(), 1);
    assert_eq!(game.moves_made, 0);
    assert!(!game.undo(), "history is empty");
}

#[test]
fn auto_to_foundations_sends_every_fitting_top_card_up() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.foundations[Suit::Spades.index()] = vec![card(Suit::Spades, 1)];
    game.tableau[0] = vec![card(Suit::Spades, 2)];
    game.waste = vec![card(Suit::Hearts, 1)];
    assert_eq!(game.auto_to_foundations(), 2);
    assert_eq!(game.foundation_count(), 3);
}

#[test]
fn can_auto_finish_only_in_the_fully_open_endgame() {
    let game = KlondikeGame::new_game(GameConfig::default(), 42);
    assert!(!game.can_auto_finish(), "a fresh deal still has a stock");

    // Fully revealed with an empty stock and waste: the finish may
    // be offered.
    let mut open = KlondikeGame::empty(GameConfig::default());
    open.tableau[0] = vec![card(Suit::Hearts, 7)];
    assert!(open.can_auto_finish());

    // Any hidden card or stock/waste card closes the endgame.
    open.tableau[1] = vec![face_down(Suit::Clubs, 9)];
    assert!(!open.can_auto_finish(), "a face-down card blocks it");
    open.tableau[1].clear();
    open.stock = vec![face_down(Suit::Clubs, 9)];
    assert!(!open.can_auto_finish(), "cards left in the stock block it");
    open.stock.clear();
    open.waste = vec![card(Suit::Clubs, 9)];
    assert!(!open.can_auto_finish(), "a card on the waste blocks it");
    open.waste.clear();
    assert!(open.can_auto_finish());

    // Once won there is nothing left to finish.
    open.tableau[0].clear();
    for suit in Suit::ALL {
        open.foundations[suit.index()] = (1..=13).map(|rank| card(suit, rank)).collect();
    }
    assert!(open.is_won());
    assert!(!open.can_auto_finish());
}

#[test]
fn won_game_is_detected_and_completed_foundation_has_no_moves() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    for suit in Suit::ALL {
        game.foundations[suit.index()] = (1..=13).map(|rank| card(suit, rank)).collect();
    }
    assert!(game.is_won());
    assert!(!game.has_legal_moves());
    assert!(!game.is_lost());
}

#[test]
fn lost_game_has_no_legal_moves_including_stock() {
    let config = GameConfig {
        pass_limit: Some(0),
        ..GameConfig::default()
    };
    let mut game = KlondikeGame::empty(config);
    // A lone 2S buried under nothing playable: no Ace anywhere, no stock.
    game.tableau[0] = vec![card(Suit::Spades, 2)];
    game.waste = vec![card(Suit::Hearts, 2)];
    assert!(!game.has_legal_moves());
    assert!(game.is_lost());
    // Drawing from a non-empty stock always counts as a legal action.
    game.stock = vec![face_down(Suit::Clubs, 9)];
    assert!(game.has_legal_moves());
    assert!(!game.is_lost());
}

#[test]
fn failed_moves_do_not_change_state_or_push_history() {
    let mut game = KlondikeGame::empty(GameConfig::default());
    game.tableau[0] = vec![card(Suit::Hearts, 7)];
    game.tableau[1] = vec![card(Suit::Diamonds, 8)];
    assert!(!game.move_to_tableau(Source::Tableau { pile: 0, start: 0 }, 1));
    assert_eq!(game.moves_made, 0);
    assert!(!game.undo());
}

#[test]
fn debug_position_is_one_foundation_move_from_winning() {
    let mut game = KlondikeGame::debug_one_move_from_win(GameConfig::default());
    assert_eq!(game.foundation_count(), 51);
    assert!(!game.is_won());
    assert!(!game.is_lost());
    assert!(game.has_legal_moves());
    // Spades stop at the Queen; the other foundations are complete.
    assert_eq!(game.foundations[Suit::Spades.index()].len(), 12);
    let Some(top_card) = game.foundations[Suit::Spades.index()].last() else {
        unreachable!("top")
    };
    assert_eq!(top_card.label(), "QS");
    for suit in [Suit::Hearts, Suit::Diamonds, Suit::Clubs] {
        assert_eq!(game.foundations[suit.index()].len(), 13, "{suit:?}");
    }
    // The one remaining card is the King of Spades, face-up alone on
    // tableau pile 0; everything else is empty.
    assert_eq!(game.tableau[0], vec![card(Suit::Spades, 13)]);
    assert!(game.tableau[1..].iter().all(|pile| pile.is_empty()));
    assert!(game.stock.is_empty());
    assert!(game.waste.is_empty());
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.passes_used, 0);
    // No other action progresses the game: there is nothing to draw,
    // and relocating the lone King to an empty pile is legal but
    // position-neutral, so undo it before the winning move.
    assert!(!game.draw_from_stock());
    assert!(game.move_to_tableau(Source::Tableau { pile: 0, start: 0 }, 1));
    assert!(game.undo());
    // The single winning move: King of Spades up to its foundation.
    assert!(game.move_to_foundation(Source::Tableau { pile: 0, start: 0 }));
    assert_eq!(game.foundation_count(), 52);
    assert!(game.is_won());
}

#[test]
fn debug_position_contains_each_card_exactly_once() {
    let game = KlondikeGame::debug_one_move_from_win(GameConfig::default());
    let mut cards: Vec<(Suit, u8)> = game
        .foundations
        .iter()
        .chain(game.tableau.iter())
        .chain([&game.stock, &game.waste])
        .flat_map(|pile| pile.iter())
        .map(|card| (card.suit, card.rank))
        .collect();
    cards.sort_by_key(|(suit, rank)| (suit.index(), *rank));
    let expected: Vec<(Suit, u8)> = Suit::ALL
        .iter()
        .flat_map(|suit| (1..=13).map(move |rank| (*suit, rank)))
        .collect();
    assert_eq!(cards, expected);
}

#[test]
fn setting_debug_position_preserves_config_and_resets_state() {
    let config = GameConfig {
        draw_count: 3,
        pass_limit: Some(2),
        allow_foundation_retreat: true,
    };
    let mut game = KlondikeGame::new_game(config, 42);
    assert!(game.draw_from_stock(), "game is under way before the reset");
    game.set_debug_one_move_from_win();
    assert_eq!(
        game.config, config,
        "rules configuration survives the reset"
    );
    assert_eq!(game.foundation_count(), 51);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.passes_used, 0);
    assert!(!game.undo(), "history from the previous deal is discarded");
}

#[test]
fn auto_finish_debug_position_needs_one_waste_to_tableau_move() {
    let mut game = KlondikeGame::debug_one_move_from_auto_finish(GameConfig::default());
    assert!(!game.is_won());
    assert!(!game.is_lost());
    assert!(game.has_legal_moves());
    // Everything off the foundations is face-up; the stock is empty
    // and the waste holds the single card still to be placed.
    assert_eq!(game.foundation_count(), 34);
    assert!(game.stock.is_empty());
    assert_eq!(game.waste, vec![card(Suit::Hearts, 5)]);
    assert_eq!(game.face_down_count(), 0);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.passes_used, 0);
    // The 5 of Hearts cannot go straight to its foundation (the 4 is
    // still on the tableau) and lands only on pile 0's 6 of Spades —
    // pile 1's top is the wrong-colour 6 of Hearts.
    assert!(!game.move_to_foundation(Source::Waste));
    assert!(!game.move_to_tableau(Source::Waste, 1));
    assert!(!game.can_auto_finish());
    assert!(game.move_to_tableau(Source::Waste, 0));
    assert!(game.waste.is_empty());
    assert!(game.can_auto_finish(), "the open endgame is reached");
    // The finish sweeps every remaining card to the foundations.
    assert_eq!(game.auto_to_foundations(), 18);
    assert!(game.is_won());
}

#[test]
fn auto_finish_debug_position_contains_each_card_exactly_once() {
    let game = KlondikeGame::debug_one_move_from_auto_finish(GameConfig::default());
    let mut cards: Vec<(Suit, u8)> = game
        .foundations
        .iter()
        .chain(game.tableau.iter())
        .chain([&game.stock, &game.waste])
        .flat_map(|pile| pile.iter())
        .map(|card| (card.suit, card.rank))
        .collect();
    cards.sort_by_key(|(suit, rank)| (suit.index(), *rank));
    let expected: Vec<(Suit, u8)> = Suit::ALL
        .iter()
        .flat_map(|suit| (1..=13).map(move |rank| (*suit, rank)))
        .collect();
    assert_eq!(cards, expected);
}

#[test]
fn setting_auto_finish_debug_position_preserves_config_and_resets_state() {
    let config = GameConfig {
        draw_count: 3,
        pass_limit: Some(2),
        allow_foundation_retreat: true,
    };
    let mut game = KlondikeGame::new_game(config, 42);
    assert!(game.draw_from_stock(), "game is under way before the reset");
    game.set_debug_one_move_from_auto_finish();
    assert_eq!(
        game.config, config,
        "rules configuration survives the reset"
    );
    assert_eq!(game.foundation_count(), 34);
    assert_eq!(game.moves_made, 0);
    assert_eq!(game.passes_used, 0);
    assert!(!game.undo(), "history from the previous deal is discarded");
}
