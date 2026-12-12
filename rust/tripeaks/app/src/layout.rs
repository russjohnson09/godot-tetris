//! TriPeaks geometry: window size, card positions, hit tests.
//! Rendering and input both go through these helpers so the visual
//! layout and clickable regions can never drift apart.
//!
//! Three overlapping peaks sit above a row of ten base cards. Each
//! lower peak card is centred over the pair of base cards covering
//! it, each middle card over its two lower cards, and each peak top
//! over its two middle cards — so the layout mirrors the core's
//! exposure rules exactly. Rows overlap vertically (and cards within
//! a row overlap horizontally), so hit tests walk front-to-back:
//! base row first, then lower, middle, and top peak cards, each
//! right-to-left, returning the topmost *present* card under the
//! point.

use tripeaks_core::{BASE_CARDS, TriPeaksGame};

pub const WINDOW_WIDTH: f32 = 900.0;
pub const WINDOW_HEIGHT: f32 = 660.0;

pub const CARD_WIDTH: f32 = 92.0;
pub const CARD_HEIGHT: f32 = 124.0;
/// Horizontal distance between neighbouring base cards.
const BASE_STEP_X: f32 = 62.0;
/// Top edge of the peak tops.
pub const PEAK_TOP_Y: f32 = 88.0;
/// Vertical distance between the peak rows (top / middle / lower).
const PEAK_ROW_STEP_Y: f32 = 38.0;
/// Top edge of the base row.
pub const BASE_Y: f32 = PEAK_TOP_Y + 3.0 * PEAK_ROW_STEP_Y;
/// Top edge of the stock/waste row.
pub const PILE_Y: f32 = BASE_Y + CARD_HEIGHT + 58.0;

/// Clickable region identified by a mouse press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stock,
    Waste,
    /// A present peak card by global index `0..PEAK_CARDS`.
    Peak(usize),
    /// A present base card by index `0..BASE_CARDS`.
    Base(usize),
}

/// Left edge of base card 0.
fn base_x0() -> f32 {
    (WINDOW_WIDTH - ((BASE_CARDS - 1) as f32 * BASE_STEP_X + CARD_WIDTH)) / 2.0
}

/// Top-left corner of base card `index`.
pub fn base_pos(index: usize) -> (f32, f32) {
    (base_x0() + index as f32 * BASE_STEP_X, BASE_Y)
}

/// Top-left corner of the lower card `lc` (0–2, left-to-right) of
/// peak `peak`: centred over the two base cards covering it, whose
/// indices are `3 * peak + lc` and `3 * peak + lc + 1`.
fn lower_pos(peak: usize, lc: usize) -> (f32, f32) {
    let first_coverer = 3 * peak + lc;
    (base_x0() + first_coverer as f32 * BASE_STEP_X + BASE_STEP_X / 2.0, lower_y())
}

fn middle_y() -> f32 {
    PEAK_TOP_Y + PEAK_ROW_STEP_Y
}

fn lower_y() -> f32 {
    PEAK_TOP_Y + 2.0 * PEAK_ROW_STEP_Y
}

/// Top-left corner of peak card `index` (`peak * 6 + local`, local
/// 0 = top, 1–2 = middle, 3–5 = lower).
pub fn peak_pos(index: usize) -> (f32, f32) {
    let (peak, local) = (index / 6, index % 6);
    match local {
        0 => {
            // Top: centred over its two middle cards.
            let (x, _) = peak_pos(peak * 6 + 1);
            (x + BASE_STEP_X / 2.0, PEAK_TOP_Y)
        }
        1 => {
            // Middle-left: centred over lower-left and lower-middle.
            let (x, _) = lower_pos(peak, 0);
            (x + BASE_STEP_X / 2.0, middle_y())
        }
        2 => {
            // Middle-right: centred over lower-middle and lower-right.
            let (x, _) = lower_pos(peak, 1);
            (x + BASE_STEP_X / 2.0, middle_y())
        }
        _ => lower_pos(peak, local - 3),
    }
}

/// Top-left corner of the stock pile (left of the waste).
pub fn stock_pos() -> (f32, f32) {
    (WINDOW_WIDTH / 2.0 - CARD_WIDTH - 20.0, PILE_Y)
}

/// Top-left corner of the waste pile.
pub fn waste_pos() -> (f32, f32) {
    (WINDOW_WIDTH / 2.0 + 20.0, PILE_Y)
}

fn in_rect(point: (f32, f32), pos: (f32, f32)) -> bool {
    point.0 >= pos.0
        && point.0 < pos.0 + CARD_WIDTH
        && point.1 >= pos.1
        && point.1 < pos.1 + CARD_HEIGHT
}

/// Which zone, if any, contains the point. The stock/waste row does
/// not overlap the tableau, so it is tested first; tableau cards are
/// tested front-to-back (base, then lower, middle, and top peak
/// cards, each row right-to-left) so a covering card wins over the
/// card it overlaps, and slots already removed are skipped.
pub fn hit_test(game: &TriPeaksGame, point: (f32, f32)) -> Option<Zone> {
    if in_rect(point, stock_pos()) {
        return Some(Zone::Stock);
    }
    if in_rect(point, waste_pos()) {
        return Some(Zone::Waste);
    }
    for index in (0..BASE_CARDS).rev() {
        if game.base[index].is_some() && in_rect(point, base_pos(index)) {
            return Some(Zone::Base(index));
        }
    }
    // Peak rows back-to-front in draw order means front-to-back in
    // hit order is lower, then middle, then top.
    for local in [5usize, 4, 3, 2, 1, 0] {
        for peak in (0..3).rev() {
            let index = peak * 6 + local;
            if game.peaks[index].is_some() && in_rect(point, peak_pos(index)) {
                return Some(Zone::Peak(index));
            }
        }
    }
    None
}

/// Peak indices in draw order: top row first, then middle, then
/// lower cards, so each row overlaps the one above it.
pub fn peaks_in_draw_order() -> impl Iterator<Item = usize> {
    (0..3).flat_map(|row| {
        let locals: &[usize] = match row {
            0 => &[0],
            1 => &[1, 2],
            _ => &[3, 4, 5],
        };
        (0..3).flat_map(move |peak| locals.iter().map(move |&local| peak * 6 + local))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripeaks_core::{Card, Suit, TriPeaksConfig};

    fn card(suit: Suit, rank: u8) -> Card {
        Card::new(suit, rank)
    }

    fn center(pos: (f32, f32)) -> (f32, f32) {
        (pos.0 + CARD_WIDTH / 2.0, pos.1 + CARD_HEIGHT / 2.0)
    }

    #[test]
    fn stock_and_waste_zones_hit() {
        let game = TriPeaksGame::empty(TriPeaksConfig::default());
        let (sx, sy) = stock_pos();
        assert_eq!(hit_test(&game, (sx + 1.0, sy + 1.0)), Some(Zone::Stock));
        let (wx, wy) = waste_pos();
        assert_eq!(hit_test(&game, (wx + 1.0, wy + 1.0)), Some(Zone::Waste));
    }

    #[test]
    fn base_card_center_hits_base_card() {
        let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
        game.base[4] = Some(card(Suit::Hearts, 6));
        assert_eq!(
            hit_test(&game, center(base_pos(4))),
            Some(Zone::Base(4))
        );
    }

    #[test]
    fn peak_top_center_hits_peak_top() {
        let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
        game.peaks[6] = Some(card(Suit::Spades, 13)); // top of peak 1
        assert_eq!(
            hit_test(&game, center(peak_pos(6))),
            Some(Zone::Peak(6))
        );
    }

    #[test]
    fn empty_slots_are_not_hit() {
        let game = TriPeaksGame::empty(TriPeaksConfig::default());
        assert_eq!(hit_test(&game, center(base_pos(0))), None);
        assert_eq!(hit_test(&game, center(peak_pos(3))), None);
    }

    #[test]
    fn covering_base_card_wins_over_lower_peak_card() {
        // Peak 0's lower-left card (index 3) is centred over base
        // cards 0 and 1, so it overlaps both; a point over base 1 in
        // the overlap region must hit the base card while it is
        // present, then the peak card once the base card is gone.
        let mut game = TriPeaksGame::empty(TriPeaksConfig::default());
        game.peaks[3] = Some(card(Suit::Clubs, 2));
        game.base[1] = Some(card(Suit::Hearts, 4));
        let (lx, ly) = peak_pos(3);
        let (bx, by) = base_pos(1);
        let overlap = (bx.max(lx) + 1.0, by.max(ly) + 1.0);
        assert_eq!(hit_test(&game, overlap), Some(Zone::Base(1)));
        game.base[1] = None;
        assert_eq!(hit_test(&game, overlap), Some(Zone::Peak(3)));
    }

    #[test]
    fn lower_cards_are_centred_over_their_base_coverers() {
        for peak in 0..3 {
            for lc in 0..3usize {
                let (first, _) = base_pos(3 * peak + lc);
                let (second, _) = base_pos(3 * peak + lc + 1);
                let (lower, _) = peak_pos(peak * 6 + 3 + lc);
                // Centred exactly between the coverers' left edges
                // offset by half a base step.
                assert_eq!(lower, first + BASE_STEP_X / 2.0);
                assert_eq!(lower, second - BASE_STEP_X / 2.0);
            }
        }
    }

    #[test]
    fn draw_order_lists_every_peak_once_back_to_front() {
        // Tops (local 0) first across all peaks, then middles
        // (locals 1-2), then lowers (locals 3-5).
        let expected = vec![
            0, 6, 12, // tops
            1, 2, 7, 8, 13, 14, // middles
            3, 4, 5, 9, 10, 11, 15, 16, 17, // lowers
        ];
        assert_eq!(peaks_in_draw_order().collect::<Vec<_>>(), expected);
    }
}
