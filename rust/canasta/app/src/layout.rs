//! Table geometry: where everything is drawn and what a click lands
//! on. All rectangles here are the single source of truth shared by
//! `render` (drawing) and `main` (hit testing), the same split the
//! Golf app uses.
//!
//! Layout (1024×768):
//! - header: scores + ticker, top-left
//! - partner's card backs: top-centre fan
//! - "US" meld chips row under the partner, "THEM" below it, each
//!   ending with a red-three indicator
//! - stock & discard piles: centre
//! - left/right opponents' card backs: vertical fans at the sides
//! - your hand: fanned along the bottom (click to select)
//! - action buttons: bottom row

use ggez::graphics::Rect;
use std::collections::HashSet;

pub const WINDOW_WIDTH: f32 = 1024.0;
pub const WINDOW_HEIGHT: f32 = 768.0;

pub const CARD_WIDTH: f32 = 54.0;
pub const CARD_HEIGHT: f32 = 76.0;

/// Raised offset for a selected hand card.
pub const SELECTED_RAISE: f32 = 14.0;

// --- Header ---------------------------------------------------------------

pub const SCORES_POS: (f32, f32) = (16.0, 10.0);
pub const TICKER_POS: (f32, f32) = (16.0, 40.0);

// --- Partner (top) ----------------------------------------------------------

pub const PARTNER_TOP: f32 = 76.0;
pub const PARTNER_LABEL_Y: f32 = 66.0;

/// Card-back fan for an opponent with `count` cards, centred in
/// `center` horizontally at `top`, overlapping by `step`.
pub fn fan_positions(count: usize, center_x: f32, top: f32, step: f32) -> Vec<(f32, f32)> {
    if count == 0 {
        return Vec::new();
    }
    let total_w = CARD_WIDTH + (count - 1) as f32 * step;
    let start_x = center_x - total_w / 2.0;
    (0..count)
        .map(|i| (start_x + i as f32 * step, top))
        .collect()
}

/// Vertical fan (left/right opponents): `top` is the first card's y.
pub fn column_positions(count: usize, x: f32, top: f32, step: f32) -> Vec<(f32, f32)> {
    (0..count).map(|i| (x, top + i as f32 * step)).collect()
}

// --- Meld strips --------------------------------------------------------------

pub const US_MELDS_Y: f32 = 176.0;
pub const THEM_MELDS_Y: f32 = 216.0;
pub const MELD_CHIP_HEIGHT: f32 = 30.0;
pub const MELD_LABEL_X: f32 = 16.0;
pub const MELDS_START_X: f32 = 84.0;
/// Right edge meld chips may reach (red-three pips live beyond it).
pub const MELDS_END_X: f32 = 900.0;

/// Rectangle for meld chip `idx` of `count` on a strip at `y`.
/// Chips shrink if a team has many melds.
pub fn meld_chip_rect(idx: usize, count: usize, y: f32) -> Rect {
    let gap = 6.0;
    let avail = MELDS_END_X - MELDS_START_X;
    let ideal_w: f32 = 76.0;
    let w = if count == 0 {
        ideal_w
    } else {
        let fit = (avail - gap * (count - 1) as f32) / count as f32;
        ideal_w.min(fit).max(30.0)
    };
    Rect::new(
        MELDS_START_X + idx as f32 * (w + gap),
        y,
        w,
        MELD_CHIP_HEIGHT,
    )
}

/// Centre of the red-three pips for one strip.
pub fn red_three_pips_center(y: f32) -> (f32, f32) {
    ((MELDS_END_X + WINDOW_WIDTH - 16.0) / 2.0, y + MELD_CHIP_HEIGHT / 2.0)
}

// --- Centre piles ---------------------------------------------------------------

pub const STOCK_POS: (f32, f32) = (372.0, 322.0);
pub const DISCARD_POS: (f32, f32) = (468.0, 322.0);

pub fn stock_rect() -> Rect {
    Rect::new(STOCK_POS.0, STOCK_POS.1, CARD_WIDTH, CARD_HEIGHT)
}

pub fn discard_rect() -> Rect {
    Rect::new(DISCARD_POS.0, DISCARD_POS.1, CARD_WIDTH, CARD_HEIGHT)
}

// --- Side opponents -------------------------------------------------------------

pub const LEFT_X: f32 = 18.0;
pub const LEFT_TOP: f32 = 300.0;
pub const LEFT_LABEL_POS: (f32, f32) = (18.0, 272.0);
pub const RIGHT_X: f32 = WINDOW_WIDTH - 18.0 - CARD_WIDTH;
pub const RIGHT_TOP: f32 = 300.0;
pub const RIGHT_LABEL_POS: (f32, f32) = (WINDOW_WIDTH - 130.0, 272.0);

// --- Your hand (bottom fan) -------------------------------------------------------

pub const HAND_TOP: f32 = 540.0;
/// Widest the fanned hand may be.
pub const HAND_MAX_WIDTH: f32 = 952.0;
pub const HAND_STEP: f32 = 36.0;

/// Step between neighbouring hand cards for a hand of `count`.
pub fn hand_step(count: usize) -> f32 {
    if count <= 1 {
        return HAND_STEP;
    }
    let fit = (HAND_MAX_WIDTH - CARD_WIDTH) / (count - 1) as f32;
    HAND_STEP.min(fit).max(10.0)
}

/// Rectangle of hand card `index` (0 = leftmost) in a hand of
/// `hand_len`, raised when selected.
pub fn hand_card_rect(index: usize, hand_len: usize, selected: bool) -> Rect {
    let step = hand_step(hand_len);
    let total_w = CARD_WIDTH + (hand_len.saturating_sub(1)) as f32 * step;
    let start_x = (WINDOW_WIDTH - total_w) / 2.0;
    let y = if selected {
        HAND_TOP - SELECTED_RAISE
    } else {
        HAND_TOP
    };
    Rect::new(start_x + index as f32 * step, y, CARD_WIDTH, CARD_HEIGHT)
}

// --- Buttons ------------------------------------------------------------------------

/// Action buttons on the bottom row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    DrawStock,
    TakePile,
    Meld,
    Discard,
    NewMatch,
}

pub const BUTTON_Y: f32 = 688.0;
pub const BUTTON_HEIGHT: f32 = 38.0;

pub fn button_rect(button: Button) -> Rect {
    let (x, w) = match button {
        Button::DrawStock => (16.0, 150.0),
        Button::TakePile => (178.0, 150.0),
        Button::Meld => (340.0, 150.0),
        Button::Discard => (502.0, 150.0),
        Button::NewMatch => (858.0, 150.0),
    };
    Rect::new(x, BUTTON_Y, w, BUTTON_HEIGHT)
}

pub fn button_label(button: Button) -> &'static str {
    match button {
        Button::DrawStock => "Draw 2",
        Button::TakePile => "Take pile",
        Button::Meld => "Meld",
        Button::Discard => "Discard",
        Button::NewMatch => "New match",
    }
}

pub const ALL_BUTTONS: [Button; 5] = [
    Button::DrawStock,
    Button::TakePile,
    Button::Meld,
    Button::Discard,
    Button::NewMatch,
];

/// Hint/status line above the buttons.
pub const HINT_POS: (f32, f32) = (16.0, 656.0);
pub const HELP_POS: (f32, f32) = (520.0, 656.0);

// --- Hand-over overlay ---------------------------------------------------------

/// The "next hand / new match" button inside the overlay panel.
pub fn overlay_button_rect() -> Rect {
    Rect::new(
        WINDOW_WIDTH / 2.0 - 110.0,
        492.0,
        220.0,
        40.0,
    )
}

// --- Hit testing ----------------------------------------------------------------

/// What a pointer position falls on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    HandCard(usize),
    Stock,
    DiscardPile,
    Button(Button),
    OverlayButton,
}

/// Resolve a click/hover position. `hand_len`/`selected` describe the
/// human hand; `phase_over` switches the overlay button on. The hand
/// is tested back-to-front so the topmost (rightmost) card wins its
/// visible strip.
pub fn hit_at(
    pos: (f32, f32),
    hand_len: usize,
    selected: &HashSet<usize>,
    phase_over: bool,
) -> Option<Hit> {
    if phase_over && rect_contains(overlay_button_rect(), pos) {
        return Some(Hit::OverlayButton);
    }
    for button in ALL_BUTTONS {
        if rect_contains(button_rect(button), pos) {
            return Some(Hit::Button(button));
        }
    }
    if rect_contains(stock_rect(), pos) {
        return Some(Hit::Stock);
    }
    if rect_contains(discard_rect(), pos) {
        return Some(Hit::DiscardPile);
    }
    for index in (0..hand_len).rev() {
        let rect = hand_card_rect(index, hand_len, selected.contains(&index));
        if rect_contains(rect, pos) {
            return Some(Hit::HandCard(index));
        }
    }
    None
}

fn rect_contains(rect: Rect, pos: (f32, f32)) -> bool {
    pos.0 >= rect.x && pos.0 <= rect.x + rect.w && pos.1 >= rect.y && pos.1 <= rect.y + rect.h
}
