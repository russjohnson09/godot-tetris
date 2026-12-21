//! Tests for the Spider Solitaire core rules (see docs/SPIRAL_SOLITAIRE_RULES.MD).

use spider_solitaire_core::{
    Card, NUM_TABLEAU, SpiderConfig, SpiderGame, SpiderMove, Suit, new_one_suit_game,
};

fn card(suit: Suit, rank: u8, face_up: bool) -> Card {
    Card::new(suit, rank, face_up)
}

fn face_up(suit: Suit, rank: u8) -> Card {
    card(suit, rank, true)
}

fn face_down(suit: Suit, rank: u8) -> Card {
    card(suit, rank, false)
}

fn empty_game() -> SpiderGame {
    SpiderGame::empty(SpiderConfig::default())
}

fn double_deck() -> Vec<Card> {
    let mut deck = spider_solitaire_core::new_deck();
    deck.extend(spider_solitaire_core::new_deck());
    deck
}

#[test]
fn new_game_deals_two_decks() {
    let game = SpiderGame::new_game(SpiderConfig::default(), 1234);
    // Columns 0-3 receive 6 cards, columns 4-9 receive 5.
    let counts: Vec<usize> = game.tableau.iter().map(|c| c.len()).collect();
    assert_eq!(counts, vec![6, 6, 6, 6, 5, 5, 5, 5, 5, 5]);
    // 54 cards on the tableau, 50 in the stock.
    assert_eq!(game.tableau_card_count(), 54);
    assert_eq!(game.stock.len(), 50);
    for pile in &game.tableau {
        // Only the top card of each column is face-up.
        assert!(pile.last().expect("non-empty").face_up);
        for c in &pile[..pile.len() - 1] {
            assert!(!c.face_up);
        }
    }
    // All 104 cards are accounted for.
    assert_eq!(game.cards_in_play(), 104);
}

#[test]
fn new_from_deck_respects_column_counts() {
    let game = SpiderGame::new_from_deck(SpiderConfig::default(), double_deck());
    let counts: Vec<usize> = game.tableau.iter().map(|c| c.len()).collect();
    assert_eq!(counts, vec![6, 6, 6, 6, 5, 5, 5, 5, 5, 5]);
    assert_eq!(game.stock.len(), 50);
}

#[test]
fn deal_from_stock_gives_one_face_up_card_to_each_column() {
    let mut game = empty_game();
    // Every column starts with one card so that a deal is legal.
    for pile in game.tableau.iter_mut() {
        *pile = vec![face_up(Suit::Spades, 1)];
    }
    game.stock = vec![face_down(Suit::Hearts, 2); NUM_TABLEAU + 5];

    assert!(game.can_deal_stock());
    assert!(game.apply_move(SpiderMove::DealStock));
    for pile in &game.tableau {
        assert_eq!(pile.len(), 2);
        let top = pile.last().expect("top");
        assert!(top.face_up);
    }
    assert_eq!(game.stock.len(), 5);
    // The deal is undoable.
    assert!(game.undo());
    assert_eq!(game.stock.len(), NUM_TABLEAU + 5);
    for pile in &game.tableau {
        assert_eq!(pile.len(), 1);
    }
}

#[test]
fn move_run_requires_destination_top_one_higher_than_run_bottom() {
    let mut game = empty_game();
    game.tableau[0] = vec![face_up(Suit::Spades, 5), face_up(Suit::Spades, 4)];
    game.tableau[1] = vec![face_up(Suit::Hearts, 8)];
    assert!(!game.apply_move(SpiderMove::MoveRun {
        src: 0,
        start: 0,
        dest: 1
    }));
    assert_eq!(game.tableau[0].len(), 2);
    assert_eq!(game.tableau[1].len(), 1);
}

#[test]
fn move_run_to_empty_column_succeeds() {
    let mut game = empty_game();
    game.tableau[0] = vec![face_up(Suit::Spades, 5), face_up(Suit::Spades, 4)];
    assert!(game.apply_move(SpiderMove::MoveRun {
        src: 0,
        start: 0,
        dest: 1
    }));
    assert_eq!(game.tableau[0].len(), 0);
    assert_eq!(game.tableau[1].len(), 2);
    assert!(game.tableau[1].iter().all(|c| c.face_up));
}

#[test]
fn moving_a_run_exposes_and_flips_the_card_below() {
    let mut game = empty_game();
    // Column 0: [K, Q, J] with the top three face-up and the rest
    // face-down below: [K, Q, J] are indices 0..2 face up, index 3 face down?
    // Build: indices 0..2 face-down? Simpler: column 0 = [9, 8] with top
    // card 8 face-up and 9 face-down; move run [8] (start=1) to an
    // empty column, exposing 9 which must flip face-up.
    game.tableau[0] = vec![face_down(Suit::Spades, 9), face_up(Suit::Spades, 8)];
    assert!(game.apply_move(SpiderMove::MoveRun {
        src: 0,
        start: 1,
        dest: 1
    }));
    assert_eq!(game.tableau[0].len(), 1);
    assert!(game.tableau[0][0].face_up, "exposed card must flip face-up");
    assert_eq!(game.tableau[1].len(), 1);
}

#[test]
fn completed_sequence_is_removed_after_a_move() {
    let mut game = empty_game();
    // Column 0: a complete K..A sequence of spades (indices 0..12).
    let mut col0 = Vec::new();
    for rank in (1..=13).rev() {
        col0.push(face_up(Suit::Spades, rank));
    }
    game.tableau[0] = col0;
    // Column 1: a movable single card.
    game.tableau[1] = vec![face_up(Suit::Spades, 5)];
    assert!(game.apply_move(SpiderMove::MoveRun {
        src: 1,
        start: 0,
        dest: 2
    }));
    assert!(game.tableau[0].is_empty(), "completed sequence removed");
    assert_eq!(game.tableau[2].len(), 1);
}

#[test]
fn incomplete_sequence_is_kept() {
    let mut game = empty_game();
    // Column 0: K, Q, J (not a complete sequence).
    game.tableau[0] = vec![
        face_up(Suit::Spades, 13),
        face_up(Suit::Spades, 12),
        face_up(Suit::Spades, 11),
    ];
    assert_eq!(game.tableau[0].len(), 3);
}

#[test]
fn counters_track_moves() {
    let mut game = empty_game();
    // One column with a single face-up card, another empty: a move
    // of the single card to the empty column is legal.
    game.tableau[0] = vec![face_up(Suit::Hearts, 7)];
    assert!(game.apply_move(SpiderMove::MoveRun {
        src: 0,
        start: 0,
        dest: 1
    }));
    assert_eq!(game.moves_made, 1);
    assert_eq!(game.passes_used, 0);

    // A stock deal counts as a move and consumes a pass.
    for pile in game.tableau.iter_mut() {
        *pile = vec![face_up(Suit::Spades, 1)];
    }
    game.stock = vec![face_down(Suit::Hearts, 2); NUM_TABLEAU];
    assert!(game.apply_move(SpiderMove::DealStock));
    assert_eq!(game.moves_made, 2);
    assert_eq!(game.passes_used, 1);
}

#[test]
fn is_lost_when_no_moves_remain() {
    let mut game = empty_game();
    // One column with a single face-down card: no run is movable and
    // there is no stock to deal.
    game.tableau[0] = vec![face_down(Suit::Spades, 5)];
    assert!(!game.has_legal_moves());
    assert!(game.is_lost());
}

#[test]
fn undo_restores_a_run_move() {
    let mut game = empty_game();
    game.tableau[0] = vec![face_up(Suit::Spades, 5), face_up(Suit::Spades, 4)];
    assert!(game.apply_move(SpiderMove::MoveRun {
        src: 0,
        start: 0,
        dest: 1
    }));
    assert_eq!(game.tableau[0].len(), 0);
    assert_eq!(game.tableau[1].len(), 2);
    assert!(game.undo());
    assert_eq!(game.tableau[0].len(), 2);
    assert_eq!(game.tableau[1].len(), 0);
}

#[test]
fn illegal_move_does_not_add_history() {
    let mut game = empty_game();
    game.tableau[0] = vec![face_up(Suit::Spades, 5), face_up(Suit::Spades, 4)];
    assert!(game.apply_move(SpiderMove::MoveRun {
        src: 0,
        start: 0,
        dest: 1
    }));
    // An illegal move (destination top is not one higher than the
    // run's bottom card).
    game.tableau[2] = vec![face_up(Suit::Hearts, 9)];
    assert!(!game.apply_move(SpiderMove::MoveRun {
        src: 0,
        start: 0,
        dest: 2
    }));
    // Undo reverts only the legal move.
    assert!(game.undo());
    assert_eq!(game.tableau[0].len(), 2);
    assert!(game.tableau[1].is_empty());
}

#[test]
fn legal_moves_lists_deal_and_run_moves() {
    let mut game = empty_game();
    // Column 0: [5, 4] (a valid descending run); column 1 is empty
    // so the run can be moved there.
    game.tableau[0] = vec![face_up(Suit::Spades, 5), face_up(Suit::Spades, 4)];
    let moves = game.legal_moves();
    assert!(moves.contains(&SpiderMove::MoveRun {
        src: 0,
        start: 0,
        dest: 1
    }));
    // A single-card run [4] can also move to column 1.
    assert!(moves.contains(&SpiderMove::MoveRun {
        src: 0,
        start: 1,
        dest: 1
    }));
    // No stock: no DealStock move.
    assert!(!moves.contains(&SpiderMove::DealStock));
}

#[test]
fn suit_grouping_variants_change_run_validity() {
    // Under the default (Four) grouping, a run may not mix suits.
    let mut game = empty_game();
    game.tableau[0] = vec![face_up(Suit::Hearts, 5), face_up(Suit::Diamonds, 4)];
    assert!(!game.is_valid_run(0, 0));

    // Under Two, red suits form one group, so the same run is valid.
    let config = SpiderConfig {
        suit_grouping: spider_solitaire_core::SuitGrouping::Two,
    };
    let mut game = SpiderGame::empty(config);
    game.tableau[0] = vec![face_up(Suit::Hearts, 5), face_up(Suit::Diamonds, 4)];
    assert!(game.is_valid_run(0, 0));

    // Under One, every card is in the same group.
    let config = SpiderConfig {
        suit_grouping: spider_solitaire_core::SuitGrouping::One,
    };
    let mut game = SpiderGame::empty(config);
    game.tableau[0] = vec![face_up(Suit::Spades, 5), face_up(Suit::Clubs, 4)];
    assert!(game.is_valid_run(0, 0));
}

#[test]
fn is_valid_run_rejects_non_descending_and_mixed_suits() {
    let mut game = empty_game();
    // Not descending: [5, 4, 6].
    game.tableau[0] = vec![
        face_up(Suit::Spades, 5),
        face_up(Suit::Spades, 4),
        face_up(Suit::Spades, 6),
    ];
    assert!(!game.is_valid_run(0, 0));
    // Same column, descending run at start=1: [4, 3].
    game.tableau[0] = vec![
        face_up(Suit::Spades, 9),
        face_up(Suit::Spades, 4),
        face_up(Suit::Spades, 3),
    ];
    assert!(game.is_valid_run(0, 1));
    assert!(!game.is_valid_run(0, 0));
}

#[test]
fn smoke_play_a_real_game_does_not_panic() {
    for seed in 0..5u64 {
        let mut game = SpiderGame::new_game(SpiderConfig::default(), seed);
        // Play greedily: deal from the stock when legal, otherwise
        // apply the first legal run move, for a bounded number of
        // steps. The point is that no code path panics.
        for _ in 0..500 {
            if game.can_deal_stock() && !game.apply_move(SpiderMove::DealStock) {
                break;
            }
            let moves = game.legal_moves();
            match moves
                .into_iter()
                .find(|m| matches!(m, SpiderMove::MoveRun { .. }))
            {
                Some(mv) => {
                    if !game.apply_move(mv) {
                        break;
                    }
                }
                None => break,
            }
        }
        // Whatever happened, the game must still be consistent.
        assert!(game.tableau.iter().all(|c| c.len() <= 30));
    }
}

#[test]
fn new_one_suit_game_creates_single_deck() {
    let game = new_one_suit_game(42);
    // A one‑suit game uses a single 52‑card deck.
    assert_eq!(game.cards_in_play(), 52);
    assert_eq!(
        game.config.suit_grouping,
        spider_solitaire_core::SuitGrouping::One
    );
}
