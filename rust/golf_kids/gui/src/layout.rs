//! Golf Kids geometry: window size, card positions, hit tests.
//! Rendering and input both go through these helpers so the visual
//! layout and clickable regions can never drift apart.
//!
//! The four tableau piles are vertical stacks of face-up cards: each
//! card peeks out below the one above it, so the pile's top card
//! (last in the core's pile vector) is fully visible at the bottom of
//! its stack. A click anywhere on a pile counts as a click on that
//! pile (the core then decides whether its top card may move).

use golf_core::{GolfGame, NUM_PILES};

pub const WINDOW_WIDTH: f32 = 800.0;
pub const WINDOW_HEIGHT: f32 = 720.0;

pub const CARD_WIDTH: f32 = 100.0;
pub const CARD_HEIGHT: f32 = 136.0;
/// Horizontal distance between neighbouring tableau pile columns.
const PILE_STEP_X: f32 = 160.0;
/// Vertical strip of each buried tableau card that stays visible.
const STACK_STEP_Y: f32 = 36.0;
/// Top edge of the tableau stacks.
pub const TABLEAU_Y: f32 = 286.0;
/// Top edge of the stock/waste row.
pub const PILE_Y: f32 = 102.0;

/// Clickable region identified by a mouse press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stock,
    Waste,
    /// A tableau pile by index `0..NUM_PILES`.
    Pile(usize),
}

/// Left edge of tableau pile column `pile`.
fn pile_x(pile: usize) -> f32 {
    let total_width = (NUM_PILES - 1) as f32 * PILE_STEP_X + CARD_WIDTH;
    (WINDOW_WIDTH - total_width) / 2.0 + pile as f32 * PILE_STEP_X
}

/// Top-left corner of stock/waste row cards.
pub fn stock_pos() -> (f32, f32) {
    (WINDOW_WIDTH / 2.0 - CARD_WIDTH - 20.0, PILE_Y)
}

pub fn waste_pos() -> (f32, f32) {
    (WINDOW_WIDTH / 2.0 + 20.0, PILE_Y)
}

/// Top-left corner of the card at stack depth `depth` (0 = bottom
/// card of the pile) in pile `pile`.
pub fn card_pos(pile: usize, depth: usize) -> (f32, f32) {
    (pile_x(pile), TABLEAU_Y + depth as f32 * STACK_STEP_Y)
}

/// Top-left corner of pile `pile`'s top card, or of its (empty) slot
/// when the pile has no cards left.
pub fn top_card_pos(game: &GolfGame, pile: usize) -> (f32, f32) {
    let depth = game.tableau.get(pile).map_or(0, |cards| cards.len().saturating_sub(1));
    card_pos(pile, depth)
}

/// Top-left corner of pile `pile`'s slot (where its bottom card sits).
pub fn pile_pos(pile: usize) -> (f32, f32) {
    card_pos(pile, 0)
}

fn in_rect(point: (f32, f32), pos: (f32, f32)) -> bool {
    point.0 >= pos.0
        && point.0 < pos.0 + CARD_WIDTH
        && point.1 >= pos.1
        && point.1 < pos.1 + CARD_HEIGHT
}

/// Which zone, if any, contains the point. The stock/waste row does
/// not overlap the tableau stacks, so it is tested first; a pile is
/// hit when the point is on any of its present cards (its fully
/// visible top card is the last, bottom-most one).
pub fn hit_test(game: &GolfGame, point: (f32, f32)) -> Option<Zone> {
    if in_rect(point, stock_pos()) {
        return Some(Zone::Stock);
    }
    if in_rect(point, waste_pos()) {
        return Some(Zone::Waste);
    }
    for pile in 0..NUM_PILES {
        let held = game.tableau.get(pile).map_or(0, Vec::len);
        for depth in 0..held {
            if in_rect(point, card_pos(pile, depth)) {
                return Some(Zone::Pile(pile));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use golf_core::{Card, GolfConfig, Suit};

    fn game_with_pile(pile: usize, cards: &[Card]) -> GolfGame {
        let mut game = GolfGame::empty(GolfConfig::kid_friendly());
        game.tableau[pile] = cards.to_vec();
        game
    }

    fn center_of_pos(pos: (f32, f32)) -> (f32, f32) {
        (pos.0 + CARD_WIDTH / 2.0, pos.1 + CARD_HEIGHT / 2.0)
    }

    #[test]
    fn stock_and_waste_zones_hit() {
        let game = GolfGame::empty(GolfConfig::kid_friendly());
        let (sx, sy) = stock_pos();
        assert_eq!(hit_test(&game, (sx + 1.0, sy + 1.0)), Some(Zone::Stock));
        let (wx, wy) = waste_pos();
        assert_eq!(hit_test(&game, (wx + 1.0, wy + 1.0)), Some(Zone::Waste));
    }

    #[test]
    fn top_card_center_hits_its_pile() {
        let game = game_with_pile(
            2,
            &[
                Card::new(Suit::Hearts, 3),
                Card::new(Suit::Clubs, 9),
                Card::new(Suit::Spades, 5),
            ],
        );
        assert_eq!(
            hit_test(&game, center_of_pos(top_card_pos(&game, 2))),
            Some(Zone::Pile(2))
        );
    }

    #[test]
    fn buried_card_strip_also_hits_its_pile() {
        let game = game_with_pile(
            0,
            &[Card::new(Suit::Hearts, 3), Card::new(Suit::Clubs, 9)],
        );
        let (x, y) = card_pos(0, 0);
        // The visible strip of the bottom card pokes out above the
        // top card's top edge.
        assert_eq!(
            hit_test(&game, (x + CARD_WIDTH / 2.0, y + 4.0)),
            Some(Zone::Pile(0))
        );
    }

    #[test]
    fn empty_pile_slot_is_not_hit() {
        let game = GolfGame::empty(GolfConfig::kid_friendly());
        assert_eq!(hit_test(&game, center_of_pos(pile_pos(1))), None);
    }

    #[test]
    fn point_outside_everything_misses() {
        let game = GolfGame::new_game(GolfConfig::kid_friendly(), 42);
        assert_eq!(hit_test(&game, (4.0, WINDOW_HEIGHT - 4.0)), None);
    }
}
