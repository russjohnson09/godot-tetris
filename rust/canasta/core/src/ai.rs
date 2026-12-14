//! Simple heuristic AI for all four seats (the GUI drives seat 0 by
//! hand; seats 1–3 are played by this module, one paced action at a
//! time).
//!
//! Decisions are pure (`decide_action` reads but never mutates the
//! game) so the GUI can step AI turns at a readable pace, while
//! `take_turn` plays a whole turn at once for headless tests.
//!
//! Heuristics, deliberately simple:
//! - Draw the pile when it is not blocked and (it is sizeable, or its
//!   top card can be melded right away); otherwise draw two from stock.
//! - Meld greedily: naturals onto existing team melds first, then new
//!   melds (largest group first, 2s before jokers as wilds), then
//!   wilds onto a nearly-complete meld. Respects the first-meld
//!   minimum by adding wilds until it is met, and never melds down
//!   below two cards unless it can go out.
//! - Discard a black three if held; otherwise the cheapest singleton,
//!   avoiding ranks the opponents have melded; wilds last.

use crate::card::{Card, Rank};
use crate::game::{
    CanastaError, CanastaGame, Phase, minimum_meld, team_of,
};
use std::collections::HashSet;

/// One atomic move for the current seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiAction {
    DrawStock,
    DrawPile,
    Meld(Vec<Card>),
    Discard(Card),
}

/// Decide the current seat's next action. Pure; `None` when the
/// hand/match is over.
pub fn decide_action(game: &CanastaGame) -> Option<AiAction> {
    match game.phase {
        Phase::HandOver | Phase::MatchOver => return None,
        Phase::Draw => Some(decide_draw(game)),
        Phase::Meld => match best_meld(game, game.current_player) {
            Some(cards) => Some(AiAction::Meld(cards)),
            None => Some(AiAction::Discard(choose_discard(
                game,
                game.current_player,
            ))),
        },
    }
}

/// Play the current seat's whole turn (draw, melds, discard).
/// Returns how many actions were taken. Stops (rather than looping)
/// if an action is unexpectedly rejected.
pub fn take_turn(game: &mut CanastaGame) -> usize {
    let mut actions = 0;
    while actions < 64 {
        let Some(action) = decide_action(game) else {
            break;
        };
        let is_discard = matches!(action, AiAction::Discard(_));
        if apply_action(game, action).is_err() {
            break;
        }
        actions += 1;
        if is_discard || matches!(game.phase, Phase::HandOver | Phase::MatchOver) {
            break;
        }
    }
    actions
}

/// Apply a decided action, with a stock-draw fallback if a pile take
/// is refused (defensive; `decide_action` should never ask for one).
pub fn apply_action(game: &mut CanastaGame, action: AiAction) -> Result<(), CanastaError> {
    match action {
        AiAction::DrawStock => game.draw_from_stock(),
        AiAction::DrawPile => match game.draw_from_pile() {
            Ok(()) => Ok(()),
            Err(_) => game.draw_from_stock(),
        },
        AiAction::Meld(cards) => game.meld(&cards),
        AiAction::Discard(card) => game.discard(card),
    }
}

fn decide_draw(game: &CanastaGame) -> AiAction {
    let player = game.current_player;
    let hand = &game.hands[player];
    if game.pile_block_reason(player).is_none()
        && let Some(top) = game.top_discard()
    {
        let pile_size = game.discard_pile.len();
        let can_meld_top = top.is_wild() && pile_size >= 3
            || (top.rank.is_meldable()
                && CanastaGame::natural_count(hand, top.rank) >= 2);
        if pile_size >= 4 || can_meld_top {
            return AiAction::DrawPile;
        }
    }
    AiAction::DrawStock
}

/// Wild cards in `hand`, 2s before jokers (spend the cheaper wild
/// first; jokers are kept as flexible as possible).
fn wilds_in_preference_order(hand: &[Card]) -> Vec<Card> {
    let mut twos: Vec<Card> = hand.iter().copied().filter(|c| c.rank == Rank::Two).collect();
    let mut jokers: Vec<Card> = hand.iter().copied().filter(|c| c.is_joker()).collect();
    twos.append(&mut jokers);
    sort_by_points(&mut twos);
    twos
}

fn sort_by_points(cards: &mut [Card]) {
    cards.sort_by_key(|c| c.points());
}

/// Would melding `selection` leave the hand in a stuck state?
/// (Below one card you could not discard; empty is only for going out.)
fn leaves_hand_stuck(game: &CanastaGame, hand_len: usize, selection_len: usize) -> bool {
    let remaining = hand_len.saturating_sub(selection_len);
    remaining < 2 && !game.can_go_out(team_of(game.current_player))
}

/// Find the AI's next meld selection for `player`, if it wants to meld.
fn best_meld(game: &CanastaGame, player: usize) -> Option<Vec<Card>> {
    let team = team_of(player);
    let hand = &game.hands[player];

    // 1) Naturals onto existing team melds.
    for meld in &game.melds[team] {
        let add: Vec<Card> = hand
            .iter()
            .copied()
            .filter(|c| c.rank == meld.rank)
            .collect();
        if !add.is_empty() && !leaves_hand_stuck(game, hand.len(), add.len()) {
            return Some(add);
        }
    }

    // 2) Wilds onto a nearly-complete meld (5+ cards), if spare.
    let biggest = game.melds[team].iter().max_by_key(|m| m.cards.len());
    if let Some(meld) = biggest {
        if meld.cards.len() >= 5 {
            let room = meld.natural_count().saturating_sub(meld.wild_count());
            let mut add = wilds_in_preference_order(hand);
            add.truncate(room);
            if !add.is_empty() && !leaves_hand_stuck(game, hand.len(), add.len()) {
                return Some(add);
            }
        }
    }

    // 3) New melds, largest natural group first.
    let mut groups: Vec<(Rank, Vec<Card>)> = Vec::new();
    for rank in [
        Rank::Ace,
        Rank::King,
        Rank::Queen,
        Rank::Jack,
        Rank::Ten,
        Rank::Nine,
        Rank::Eight,
        Rank::Seven,
        Rank::Six,
        Rank::Five,
        Rank::Four,
    ] {
        let naturals: Vec<Card> =
            hand.iter().copied().filter(|c| c.rank == rank).collect();
        if naturals.len() >= 2 {
            groups.push((rank, naturals));
        }
    }
    groups.sort_by(|a, b| {
        b.1.len()
            .cmp(&a.1.len())
            .then_with(|| total_points(&b.1).cmp(&total_points(&a.1)))
    });

    let wild_pool = wilds_in_preference_order(hand);
    for (_rank, naturals) in groups {
        let mut selection = naturals.clone();
        // A pair needs one wild to make three cards.
        let mut wilds_used = 0usize;
        if selection.len() < 3 {
            if let Some(w) = wild_pool.first() {
                selection.push(*w);
                wilds_used = 1;
            } else {
                continue;
            }
        }
        // First-meld minimum (when the team has not melded yet):
        // keep adding wilds (up to the natural count) until met.
        if !game.team_has_melded(team) {
            let needed = minimum_meld(game.scores[team]);
            while total_points(&selection) < needed
                && wilds_used < naturals.len()
                && wilds_used < wild_pool.len()
            {
                selection.push(wild_pool[wilds_used]);
                wilds_used += 1;
            }
            if total_points(&selection) < needed {
                continue;
            }
        }
        if leaves_hand_stuck(game, hand.len(), selection.len()) {
            continue;
        }
        return Some(selection);
    }
    None
}

fn total_points(cards: &[Card]) -> i32 {
    cards.iter().map(|c| c.points()).sum()
}

/// Pick the AI's discard.
fn choose_discard(game: &CanastaGame, player: usize) -> Card {
    let hand = &game.hands[player];
    debug_assert!(!hand.is_empty(), "cannot discard from an empty hand");

    if let Some(card) = hand.iter().find(|c| c.is_black_three()) {
        return *card;
    }

    let team = team_of(player);
    let opp_ranks: HashSet<Rank> = game.melds[1 - team]
        .iter()
        .map(|m| m.rank)
        .collect();

    // Non-wild, non-three candidates (black threes already returned).
    let mut naturals: Vec<Card> = hand
        .iter()
        .copied()
        .filter(|c| !c.is_wild() && c.rank != Rank::Three)
        .collect();
    naturals.sort_by_key(|c| c.points());

    let rank_count = |rank: Rank| hand.iter().filter(|c| c.rank == rank).count();
    let singleton = |c: &Card| rank_count(c.rank) == 1;

    // Cheapest singleton that does not feed an opponent's meld...
    if let Some(card) = naturals
        .iter()
        .find(|c| singleton(c) && !opp_ranks.contains(&c.rank))
    {
        return *card;
    }
    // ...any singleton...
    if let Some(card) = naturals.iter().find(|c| singleton(c)) {
        return *card;
    }
    // ...cheapest natural that does not feed an opponent meld...
    if let Some(card) = naturals
        .iter()
        .find(|c| !opp_ranks.contains(&c.rank))
    {
        return *card;
    }
    // ...any natural...
    if let Some(card) = naturals.first() {
        return *card;
    }
    // Hand is nothing but wilds (and maybe black threes, handled):
    // a 2 freezes the pile, which at least denies it to everyone.
    if let Some(card) = hand.iter().find(|c| c.rank == Rank::Two) {
        return *card;
    }
    hand[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Suit;
    use crate::game::Phase;

    fn card(suit: Suit, rank: Rank) -> Card {
        Card::new(suit, rank)
    }

    #[test]
    fn ai_takes_meldable_pile() {
        let mut game = CanastaGame::new_match(7);
        game.current_player = 1;
        game.phase = Phase::Draw;
        game.discard_pile = vec![
            card(Suit::Clubs, Rank::Four),
            card(Suit::Hearts, Rank::King),
        ];
        game.hands[1] = vec![
            card(Suit::Spades, Rank::King),
            card(Suit::Diamonds, Rank::King),
        ];
        // Small pile (2), but top King can meld with the pair held.
        assert_eq!(decide_action(&game), Some(AiAction::DrawPile));
    }

    #[test]
    fn ai_discards_black_three_first() {
        let mut game = CanastaGame::new_match(7);
        game.current_player = 1;
        game.phase = Phase::Meld;
        game.hands[1] = vec![
            card(Suit::Spades, Rank::Three),
            card(Suit::Spades, Rank::Ace),
            card(Suit::Hearts, Rank::Ace),
            card(Suit::Clubs, Rank::Five),
        ];
        assert_eq!(
            decide_action(&game),
            Some(AiAction::Discard(card(Suit::Spades, Rank::Three)))
        );
    }

    #[test]
    fn ai_melds_triple_kings_before_discarding() {
        let mut game = CanastaGame::new_match(7);
        game.current_player = 1;
        game.phase = Phase::Meld;
        // Team 1 has not melded this hand; the minimum at score 0 is
        // 50, so the AI must add the 2♣ wild to KKK (30+20=50).
        game.melds[1].clear();
        game.hands[1] = vec![
            card(Suit::Spades, Rank::King),
            card(Suit::Hearts, Rank::King),
            card(Suit::Diamonds, Rank::King),
            card(Suit::Clubs, Rank::Two),
            card(Suit::Clubs, Rank::Five),
            card(Suit::Clubs, Rank::Six),
        ];
        match decide_action(&game) {
            Some(AiAction::Meld(cards)) => assert_eq!(cards.len(), 4),
            other => panic!("expected a meld, got {other:?}"),
        }
    }

    /// Full AI-vs-AI match must terminate with a winner (this also
    /// smoke-tests that the AI never asks for an illegal action).
    #[test]
    fn ai_vs_ai_match_completes() {
        let mut game = CanastaGame::new_match(0xC0FFEE);
        let mut turns = 0u32;
        while game.phase != Phase::MatchOver && turns < 100_000 {
            match game.phase {
                Phase::HandOver => game.next_hand().expect("next hand"),
                Phase::MatchOver => break,
                _ => {
                    let before = game.current_player;
                    let acted = take_turn(&mut game);
                    turns += 1;
                    assert!(
                        acted > 0
                            || matches!(game.phase, Phase::HandOver | Phase::MatchOver),
                        "AI turn made no progress: player {before}, phase {:?}, hand {:?}",
                        game.phase,
                        game.hands[before].iter().map(|c| c.label()).collect::<Vec<_>>()
                    );
                    if game.phase == Phase::Draw {
                        assert_ne!(
                            game.current_player, before,
                            "turn did not advance"
                        );
                    }
                }
            }
        }
        assert_eq!(game.phase, Phase::MatchOver, "match did not finish");
        let winner = game.winner_team.expect("winner set");
        assert!(
            game.scores[winner] >= crate::game::MATCH_TARGET_SCORE,
            "winner score {} below target",
            game.scores[winner]
        );
        assert!(game.hand_number >= 1);
    }
}
