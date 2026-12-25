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

pub const CARD_WIDTH: f32 = 72.0;
pub const CARD_HEIGHT: f32 = 102.0;

/// Raised offset for a selected hand card.
pub const SELECTED_RAISE: f32 = 14.0;

// --- Header ---------------------------------------------------------------

pub const SCORES_POS: (f32, f32) = (16.0, 10.0);
pub const TICKER_POS: (f32, f32) = (16.0, 40.0);

// --- Partner (top) ----------------------------------------------------------

pub const PARTNER_TOP: f32 = 84.0;
pub const PARTNER_LABEL_Y: f32 = 60.0;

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

pub const US_MELDS_Y: f32 = 196.0;
pub const THEM_MELDS_Y: f32 = 234.0;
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
    let ideal_w: f32 = 84.0;
    let w = if count == 0 {
        ideal_w
    } else {
        let fit = (avail - gap * (count - 1) as f32) / count as f32;
        ideal_w.min(fit).max(44.0)
    };
    Rect::new(
        MELDS_START_X + idx as f32 * (w + gap),
        y,
        w,
        MELD_CHIP_HEIGHT,
    )
}

/// Centre of the four red-three pips for one strip: the "R3" label
/// sits at MELDS_END_X + 6, the pips run from MELDS_END_X + 40 in
/// 18px steps (centres END+40..END+94, centre END+67).
pub fn red_three_pips_center(y: f32) -> (f32, f32) {
    (MELDS_END_X + 67.0, y + MELD_CHIP_HEIGHT / 2.0)
}

// --- Centre piles ---------------------------------------------------------------

pub const STOCK_POS: (f32, f32) = (428.0, 300.0);
pub const DISCARD_POS: (f32, f32) = (524.0, 300.0);

pub fn stock_rect() -> Rect {
    Rect::new(STOCK_POS.0, STOCK_POS.1, CARD_WIDTH, CARD_HEIGHT)
}

pub fn discard_rect() -> Rect {
    Rect::new(DISCARD_POS.0, DISCARD_POS.1, CARD_WIDTH, CARD_HEIGHT)
}

// --- Side opponents -------------------------------------------------------------

pub const LEFT_X: f32 = 18.0;
pub const LEFT_TOP: f32 = 310.0;
pub const LEFT_LABEL_POS: (f32, f32) = (18.0, 282.0);
pub const RIGHT_X: f32 = WINDOW_WIDTH - 18.0 - CARD_WIDTH;
pub const RIGHT_TOP: f32 = 310.0;
pub const RIGHT_LABEL_POS: (f32, f32) = (WINDOW_WIDTH - 130.0, 282.0);

// --- Your hand (bottom fan) -------------------------------------------------------

pub const HAND_TOP: f32 = 548.0;
/// Widest the fanned hand may be.
pub const HAND_MAX_WIDTH: f32 = 952.0;
pub const HAND_STEP: f32 = 44.0;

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
    Pause,
    AutoPlay,
    NewMatch,
}

pub const BUTTON_Y: f32 = 688.0;
pub const BUTTON_HEIGHT: f32 = 38.0;
pub const BUTTON_WIDTH: f32 = 132.0;
pub const BUTTON_GAP: f32 = 12.0;

pub fn button_rect(button: Button) -> Rect {
    let index = ALL_BUTTONS.iter().position(|&b| b == button).unwrap_or(0) as f32;
    let x = 16.0 + index * (BUTTON_WIDTH + BUTTON_GAP);
    Rect::new(x, BUTTON_Y, BUTTON_WIDTH, BUTTON_HEIGHT)
}

/// Label for a button. `active` marks toggle states (paused /
/// all-AI mode on) so the caller can show Resume / All-AI: On.
pub fn button_label(button: Button, active: bool) -> &'static str {
    match button {
        Button::DrawStock => "Draw 2",
        Button::TakePile => "Take pile",
        Button::Meld => "Meld",
        Button::Discard => "Discard",
        Button::Pause => {
            if active {
                "Resume"
            } else {
                "Pause"
            }
        }
        Button::AutoPlay => {
            if active {
                "All-AI: On"
            } else {
                "All-AI: Off"
            }
        }
        Button::NewMatch => "New match",
    }
}

pub fn button_active(button: Button, paused: bool, autoplay: bool) -> bool {
    match button {
        Button::Pause => paused,
        Button::AutoPlay => autoplay,
        _ => false,
    }
}

pub const ALL_BUTTONS: [Button; 7] = [
    Button::DrawStock,
    Button::TakePile,
    Button::Meld,
    Button::Discard,
    Button::Pause,
    Button::AutoPlay,
    Button::NewMatch,
];

/// Hint/status line above the buttons.
pub const HINT_POS: (f32, f32) = (16.0, 656.0);
/// Keys help line below the buttons (own line: long hints on
/// HINT_POS used to run into it).
pub const HELP_POS: (f32, f32) = (16.0, 734.0);

// --- Hand-over overlay ---------------------------------------------------------

/// The "next hand / new match" button inside the overlay panel.
pub fn overlay_button_rect() -> Rect {
    Rect::new(WINDOW_WIDTH / 2.0 - 110.0, 492.0, 220.0, 40.0)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn overlaps(a: Rect, b: Rect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    #[test]
    fn button_row_fits_window_without_overlap() {
        for (i, &button) in ALL_BUTTONS.iter().enumerate() {
            let rect = button_rect(button);
            assert!(
                rect.x >= 0.0 && rect.x + rect.w <= WINDOW_WIDTH,
                "{button:?} off-window"
            );
            assert!(rect.y + rect.h <= WINDOW_HEIGHT, "{button:?} below window");
            for &other in ALL_BUTTONS.iter().skip(i + 1) {
                assert!(
                    !overlaps(rect, button_rect(other)),
                    "{button:?} overlaps {other:?}"
                );
            }
        }
    }

    #[test]
    fn pause_and_autoplay_buttons_are_hit_testable() {
        let empty: HashSet<usize> = HashSet::new();
        for button in [Button::Pause, Button::AutoPlay] {
            let rect = button_rect(button);
            let center = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
            assert_eq!(hit_at(center, 0, &empty, false), Some(Hit::Button(button)));
        }
    }

    #[test]
    fn meld_chips_do_not_overlap() {
        for count in 1..=13usize {
            for idx in 0..count {
                let rect = meld_chip_rect(idx, count, US_MELDS_Y);
                assert!(
                    rect.x + rect.w <= MELDS_END_X + 0.5,
                    "chip {idx}/{count} past strip end"
                );
                if idx + 1 < count {
                    let next = meld_chip_rect(idx + 1, count, US_MELDS_Y);
                    assert!(!overlaps(rect, next), "chips {idx}/{count} overlap");
                }
            }
        }
    }

    #[test]
    fn hand_cards_fit_window_above_buttons() {
        for count in [1usize, 11, 20, 28] {
            for i in 0..count {
                let rect = hand_card_rect(i, count, false);
                assert!(rect.x >= 0.0 && rect.x + rect.w <= WINDOW_WIDTH);
                assert!(
                    rect.y >= 0.0 && rect.y + rect.h <= BUTTON_Y,
                    "hand card {i}/{count} hits buttons"
                );
            }
            // Selected (raised) cards stay on screen too.
            let raised = hand_card_rect(0, count, true);
            assert!(raised.y >= 0.0);
        }
    }

    #[test]
    fn centre_piles_fit_between_strips_and_hand() {
        for rect in [stock_rect(), discard_rect()] {
            assert!(
                rect.y > THEM_MELDS_Y + MELD_CHIP_HEIGHT,
                "pile overlaps meld strips"
            );
            assert!(rect.y + rect.h < HAND_TOP, "pile overlaps hand");
        }
    }
}
