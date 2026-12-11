//! Board geometry: window size, card size, pile positions, hit tests.
//! Rendering and input both go through these helpers so the visual
//! layout and clickable regions can never drift apart.

use klondike_core::{Card, KlondikeGame, Source};

pub const WINDOW_WIDTH: f32 = 1024.0;
pub const WINDOW_HEIGHT: f32 = 760.0;

pub const CARD_WIDTH: f32 = 96.0;
pub const CARD_HEIGHT: f32 = 132.0;
const GAP_X: f32 = 18.0;
const MARGIN_X: f32 = 24.0;
pub const TOP_Y: f32 = 24.0;
pub const TABLEAU_Y: f32 = 196.0;
const FACE_UP_OFFSET: f32 = 30.0;
/// Vertical step between successive cards of a face-up tableau run;
/// dragging reuses it so a dragged run keeps its fanned shape.
pub const RUN_OFFSET_Y: f32 = FACE_UP_OFFSET;
const FACE_DOWN_OFFSET: f32 = 10.0;

/// Clickable region identified by a mouse press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stock,
    Waste,
    Foundation(usize),
    /// `card` is the index of the clicked card, or `None` for an empty
    /// pile slot / the area just below the pile's last card.
    Tableau {
        pile: usize,
        card: Option<usize>,
    },
}

pub fn column_x(column: usize) -> f32 {
    MARGIN_X + column as f32 * (CARD_WIDTH + GAP_X)
}

pub fn stock_pos() -> (f32, f32) {
    (column_x(0), TOP_Y)
}

pub fn waste_pos() -> (f32, f32) {
    (column_x(1), TOP_Y)
}

/// Foundations sit in columns 3–6 of the top row, one per suit.
pub fn foundation_pos(index: usize) -> (f32, f32) {
    (column_x(3 + index), TOP_Y)
}

pub fn tableau_pos(pile: usize, card_index: usize, cards: &[Card]) -> (f32, f32) {
    let y_offset: f32 = cards[..card_index]
        .iter()
        .map(|card| offset_for(card.face_up))
        .sum();
    (column_x(pile), TABLEAU_Y + y_offset)
}

fn offset_for(face_up: bool) -> f32 {
    if face_up {
        FACE_UP_OFFSET
    } else {
        FACE_DOWN_OFFSET
    }
}

fn in_rect(point: (f32, f32), x: f32, y: f32, w: f32, h: f32) -> bool {
    point.0 >= x && point.0 < x + w && point.1 >= y && point.1 < y + h
}

/// Which zone, if any, contains the point. Tableau piles are tested
/// from the top card down so the topmost visible card wins the click.
pub fn hit_test(game: &KlondikeGame, point: (f32, f32)) -> Option<Zone> {
    let (sx, sy) = stock_pos();
    if in_rect(point, sx, sy, CARD_WIDTH, CARD_HEIGHT) {
        return Some(Zone::Stock);
    }
    let (wx, wy) = waste_pos();
    if in_rect(point, wx, wy, CARD_WIDTH, CARD_HEIGHT) {
        return Some(Zone::Waste);
    }
    foundation_zone(game, point).or_else(|| tableau_zone(game, point))
}

fn foundation_zone(game: &KlondikeGame, point: (f32, f32)) -> Option<Zone> {
    (0..game.foundations.len()).find_map(|index| {
        let (x, y) = foundation_pos(index);
        in_rect(point, x, y, CARD_WIDTH, CARD_HEIGHT).then_some(Zone::Foundation(index))
    })
}

fn tableau_zone(game: &KlondikeGame, point: (f32, f32)) -> Option<Zone> {
    (0..game.tableau.len()).find_map(|pile| tableau_pile_zone(game, pile, point))
}

fn tableau_pile_zone(game: &KlondikeGame, pile: usize, point: (f32, f32)) -> Option<Zone> {
    let cards = &game.tableau[pile];
    for index in (0..cards.len()).rev() {
        let (x, y) = tableau_pos(pile, index, cards);
        if in_rect(point, x, y, CARD_WIDTH, CARD_HEIGHT) {
            return Some(Zone::Tableau {
                pile,
                card: Some(index),
            });
        }
    }
    let (x, y) = tableau_pos(pile, 0, cards);
    let height = if cards.is_empty() {
        CARD_HEIGHT
    } else {
        FACE_UP_OFFSET
    };
    in_rect(point, x, y, CARD_WIDTH, height).then_some(Zone::Tableau { pile, card: None })
}

/// Whether `card` belongs to the run selected by `source` (used to
/// highlight the selected cards in the tableau).
pub fn is_selected(source: Option<Source>, pile: usize, card_index: usize) -> bool {
    match source {
        Some(Source::Tableau { pile: p, start }) if p == pile => card_index >= start,
        _ => false,
    }
}

/// The cards `source` would move (top waste card, foundation top, or
/// the tableau run from `start`), in pile order. Empty when the source
/// pile has no such card. Used to draw the floating run while dragging.
pub fn source_cards(game: &KlondikeGame, source: Source) -> Vec<Card> {
    match source {
        Source::Waste => game.waste.last().copied().into_iter().collect(),
        Source::Foundation(index) => game.foundations[index]
            .last()
            .copied()
            .into_iter()
            .collect(),
        Source::Tableau { pile, start } => game.tableau[pile]
            .get(start..)
            .map(<[Card]>::to_vec)
            .unwrap_or_default(),
    }
}

/// Top-left corner of the first (topmost) card of `source`: the
/// waste/foundation slot, or the run's first tableau card. Dragging
/// measures its grab offset from this origin.
pub fn source_pos(game: &KlondikeGame, source: Source) -> (f32, f32) {
    match source {
        Source::Waste => waste_pos(),
        Source::Foundation(index) => foundation_pos(index),
        Source::Tableau { pile, start } => tableau_pos(pile, start, &game.tableau[pile]),
    }
}
