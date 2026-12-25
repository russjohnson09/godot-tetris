/// Window geometry and hit testing for the Spider Solitaire app.
/// Zones are identified by a mouse press; a tableau column is hit
/// when the point lies within the column's card area.
use spider_solitaire_core::{Card, NUM_TABLEAU, SpiderGame};

/// Zones that can be clicked in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stock,
    Waste,
    /// A column in the pyramid.
    Tableau {
        col: usize,
    },
}

/// Constants for the app layout.
pub const WINDOW_WIDTH: f32 = 840.0;
pub const WINDOW_HEIGHT: f32 = 700.0;
pub const CARD_WIDTH: f32 = 78.0;
pub const CARD_HEIGHT: f32 = 106.0;
const PILE_Y: f32 = 532.0;
/// Top edge of the tableau columns row.
pub const TABLEAU_Y: f32 = 24.0;
/// Horizontal distance between neighbouring tableau column x positions.
const PILE_STEP_X: f32 = 80.0;
/// Vertical step between successive cards of a column: each card
/// above overlaps the one below it by this amount.
const FACE_UP_OFFSET: f32 = 30.0;
const FACE_DOWN_OFFSET: f32 = 10.0;
pub const STOCK_POS: (f32, f32) = (WINDOW_WIDTH / 2.0 - CARD_WIDTH - 16.0, PILE_Y);
pub const WASTE_POS: (f32, f32) = (WINDOW_WIDTH / 2.0 + 16.0, PILE_Y);

/// Left edge of the column's card area for column `col`.
pub fn column_x(col: usize) -> f32 {
    let total_width = (NUM_TABLEAU - 1) as f32 * PILE_STEP_X + CARD_WIDTH;
    (WINDOW_WIDTH - total_width) / 2.0 + col as f32 * PILE_STEP_X
}

/// Vertical offset of a card relative to the card below it in the
/// same column.
pub fn card_offset(card: &Card) -> f32 {
    if card.face_up {
        FACE_UP_OFFSET
    } else {
        FACE_DOWN_OFFSET
    }
}

/// Y coordinate of the top edge of the card at index `i` in
/// column `col`'s pile.
///
/// Index 0 is the bottom of the pile (first card dealt); each card
/// sits below every card before it, so the top-facing card (the
/// last one) ends up furthest down the screen.
pub fn card_y(game: &SpiderGame, col: usize, i: usize) -> f32 {
    let cards = &game.tableau[col];
    let mut y = TABLEAU_Y;
    // Sum offsets of every card above card `i` (indices 0..i).
    for card in cards[..i].iter() {
        y += card_offset(card);
    }
    y
}

/// Y coordinate of the bottom-most card's top edge in column `col`.
///
/// The bottom-most card is the last one in the pile (the top
/// facing card); its top edge is [`card_y`] at index `len - 1`.
pub fn column_bottom_y(game: &SpiderGame, col: usize) -> f32 {
    let cards = &game.tableau[col];
    if cards.is_empty() {
        return TABLEAU_Y;
    }
    card_y(game, col, cards.len() - 1)
}

/// Returns the zone at the given point (if any).
///
/// The stock and waste zones are checked first; then the tableau
/// columns are hit when the point lies within the column's card
/// area.
pub fn hit_test(game: &SpiderGame, point: (f32, f32)) -> Option<Zone> {
    let (x, y) = point;
    // Stock zone
    let (sx, sy) = STOCK_POS;
    if x >= sx && x < sx + CARD_WIDTH && y >= sy && y < sy + CARD_HEIGHT {
        return Some(Zone::Stock);
    }
    // Waste zone
    let (wx, wy) = WASTE_POS;
    if x >= wx && x < wx + CARD_WIDTH && y >= wy && y < wy + CARD_HEIGHT {
        return Some(Zone::Waste);
    }
    // Tableau columns
    for col in 0..NUM_TABLEAU {
        let cx = column_x(col);
        if x < cx || x >= cx + CARD_WIDTH {
            continue;
        }
        let bottom_y = column_bottom_y(game, col);
        if y >= TABLEAU_Y && y < bottom_y + CARD_HEIGHT {
            return Some(Zone::Tableau { col });
        }
    }
    None
}
