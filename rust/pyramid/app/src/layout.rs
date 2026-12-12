//! Pyramid geometry: window size, card positions, hit tests.
//! Rendering and input both go through these helpers so the visual
//! layout and clickable regions can never drift apart.
//!
//! Cards overlap like a real Pyramid deal: each row sits below the
//! previous one and covers its lower half, and neighbouring cards
//! in a row overlap slightly too. Hit tests therefore walk rows
//! from the bottom up (and columns right-to-left), returning the
//! topmost *present* card under the point — once the covering cards
//! are removed, the card beneath becomes clickable.

use pyramid_core::{PYRAMID_ROWS, PyramidGame};

pub const WINDOW_WIDTH: f32 = 840.0;
pub const WINDOW_HEIGHT: f32 = 700.0;

pub const CARD_WIDTH: f32 = 78.0;
pub const CARD_HEIGHT: f32 = 106.0;
const STEP_X: f32 = 60.0;
const STEP_Y: f32 = 52.0;
/// Top edge of the apex card.
pub const PYRAMID_TOP_Y: f32 = 78.0;
/// Top edge of the stock/waste row below the pyramid. Its labels
/// sit 24px above it, clear of the pyramid's bottom row.
pub const PILE_Y: f32 = 532.0;

/// Clickable region identified by a mouse press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stock,
    Waste,
    /// A present pyramid card at (`row`, `col`).
    Pyramid {
        row: usize,
        col: usize,
    },
}

/// Top-left corner of a pyramid card slot.
pub fn card_pos(row: usize, col: usize) -> (f32, f32) {
    let bottom_row = PYRAMID_ROWS - 1;
    let bottom_x = (WINDOW_WIDTH - (bottom_row as f32 * STEP_X + CARD_WIDTH)) / 2.0;
    let first_x = bottom_x + (bottom_row - row) as f32 * STEP_X / 2.0;
    (
        first_x + col as f32 * STEP_X,
        PYRAMID_TOP_Y + row as f32 * STEP_Y,
    )
}

/// Top-left corner of the stock pile (left of the waste).
pub fn stock_pos() -> (f32, f32) {
    (WINDOW_WIDTH / 2.0 - CARD_WIDTH - 16.0, PILE_Y)
}

/// Top-left corner of the waste pile.
pub fn waste_pos() -> (f32, f32) {
    (WINDOW_WIDTH / 2.0 + 16.0, PILE_Y)
}

fn in_rect(point: (f32, f32), pos: (f32, f32)) -> bool {
    point.0 >= pos.0
        && point.0 < pos.0 + CARD_WIDTH
        && point.1 >= pos.1
        && point.1 < pos.1 + CARD_HEIGHT
}

/// Which zone, if any, contains the point. The stock/waste row does
/// not overlap the pyramid, so it is tested first; pyramid cards are
/// tested bottom-row-first so a covering card wins over the card it
/// overlaps, and slots already removed are skipped.
pub fn hit_test(game: &PyramidGame, point: (f32, f32)) -> Option<Zone> {
    if in_rect(point, stock_pos()) {
        return Some(Zone::Stock);
    }
    if in_rect(point, waste_pos()) {
        return Some(Zone::Waste);
    }
    pyramid_zone(game, point)
}

fn pyramid_zone(game: &PyramidGame, point: (f32, f32)) -> Option<Zone> {
    for row in (0..PYRAMID_ROWS).rev() {
        for col in (0..=row).rev() {
            if game.pyramid[row][col].is_some() && in_rect(point, card_pos(row, col)) {
                return Some(Zone::Pyramid { row, col });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use pyramid_core::{Card, PyramidConfig, Suit};

    fn game_with(cards: &[(usize, usize, Card)]) -> PyramidGame {
        let mut game = PyramidGame::empty(PyramidConfig::default());
        for &(row, col, card) in cards {
            game.pyramid[row][col] = Some(card);
        }
        game
    }

    fn center(row: usize, col: usize) -> (f32, f32) {
        let (x, y) = card_pos(row, col);
        (x + CARD_WIDTH / 2.0, y + CARD_HEIGHT / 2.0)
    }

    #[test]
    fn stock_and_waste_zones_hit() {
        let game = PyramidGame::empty(PyramidConfig::default());
        let (sx, sy) = stock_pos();
        assert_eq!(hit_test(&game, (sx + 1.0, sy + 1.0)), Some(Zone::Stock));
        let (wx, wy) = waste_pos();
        assert_eq!(hit_test(&game, (wx + 1.0, wy + 1.0)), Some(Zone::Waste));
    }

    #[test]
    fn apex_center_hits_apex_card() {
        let game = game_with(&[(0, 0, Card::new(Suit::Spades, 1))]);
        assert_eq!(
            hit_test(&game, center(0, 0)),
            Some(Zone::Pyramid { row: 0, col: 0 })
        );
    }

    #[test]
    fn empty_slot_is_not_hit() {
        let game = PyramidGame::empty(PyramidConfig::default());
        assert_eq!(hit_test(&game, center(6, 3)), None);
    }

    #[test]
    fn covering_card_wins_until_removed() {
        // (6, 0) overlaps (5, 0): a point in their overlap region
        // hits the lower card while it is present, then the upper
        // card once the lower one is gone.
        let mut game = game_with(&[
            (5, 0, Card::new(Suit::Hearts, 2)),
            (6, 0, Card::new(Suit::Clubs, 3)),
        ]);
        let (ux, uy) = card_pos(5, 0);
        let (lx, ly) = card_pos(6, 0);
        let overlap = (lx.max(ux) + 1.0, ly.max(uy) + 1.0);
        assert_eq!(
            hit_test(&game, overlap),
            Some(Zone::Pyramid { row: 6, col: 0 })
        );
        game.pyramid[6][0] = None;
        assert_eq!(
            hit_test(&game, overlap),
            Some(Zone::Pyramid { row: 5, col: 0 })
        );
    }

    #[test]
    fn pile_labels_clear_the_bottom_pyramid_row() {
        // The STOCK/WASTE labels are drawn 24px above PILE_Y; they
        // must not sit underneath the pyramid's bottom row.
        let bottom_row_bottom = card_pos(PYRAMID_ROWS - 1, 0).1 + CARD_HEIGHT;
        assert!(
            PILE_Y - 24.0 >= bottom_row_bottom,
            "pile labels at {} overlap bottom row ending at {}",
            PILE_Y - 24.0,
            bottom_row_bottom
        );
        // And the whole pile row must fit above the help line.
        assert!(PILE_Y + CARD_HEIGHT <= WINDOW_HEIGHT - 24.0);
    }
}
