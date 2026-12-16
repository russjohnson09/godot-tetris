//! Board geometry and hit testing for the wine glasses puzzle.
//!
//! Four glasses stand in a row on a table line. Each glass is drawn
//! from a small set of polygons (foot, stem, bowl) defined in
//! "height above the table" coordinates; upside-down glasses mirror
//! that geometry vertically so the rim rests on the table.

use ggez::glam::Vec2;

/// Window width in logical pixels.
pub const WINDOW_WIDTH: f32 = 900.0;
/// Window height in logical pixels.
pub const WINDOW_HEIGHT: f32 = 560.0;

/// Total height of one glass (foot bottom to rim).
pub const GLASS_HEIGHT: f32 = 190.0;
/// Half-width of the glass foot.
pub const FOOT_HALF: f32 = 38.0;
/// Height of the foot.
pub const FOOT_H: f32 = 10.0;
/// Half-width of the stem.
pub const STEM_HALF: f32 = 5.0;
/// Height of the stem (top of foot to bottom of bowl).
pub const STEM_H: f32 = 58.0;
/// Half-width of the bowl where it meets the stem.
pub const BOWL_BOTTOM_HALF: f32 = 16.0;
/// Half-width of the bowl at the rim.
pub const BOWL_TOP_HALF: f32 = 46.0;
/// Half-width of the liquid surface inside an upright glass.
pub const LIQUID_TOP_HALF: f32 = 39.0;
/// Height of the liquid surface above the table.
pub const LIQUID_TOP_H: f32 = 150.0;
/// Half-width of the liquid where it meets the bowl bottom.
pub const LIQUID_BOTTOM_HALF: f32 = 22.0;
/// Height where the liquid starts (just above the bowl bottom).
pub const LIQUID_BOTTOM_H: f32 = 82.0;

/// Y coordinate of the table surface the glasses rest on.
pub fn table_y() -> f32 {
    WINDOW_HEIGHT - 130.0
}

/// Horizontal center of glass `index` (0..4).
pub fn glass_center_x(index: usize) -> f32 {
    let spacing = WINDOW_WIDTH / 5.0;
    spacing * (index as f32 + 1.0)
}

/// Converts a height above the table into a screen Y. Upright glasses
/// grow upward from the table; upside-down glasses are mirrored so
/// their rim (the highest point when upright) touches the table.
pub fn screen_y(height: f32, upright: bool) -> f32 {
    if upright {
        table_y() - height
    } else {
        table_y() - (GLASS_HEIGHT - height)
    }
}

/// Hit test: which glass (if any) contains point (x, y)?
pub fn glass_at(x: f32, y: f32) -> Option<usize> {
    let top = table_y() - GLASS_HEIGHT - 15.0;
    let bottom = table_y() + 15.0;
    if y < top || y > bottom {
        return None;
    }
    let strip_half = WINDOW_WIDTH / 10.0;
    for i in 0..4 {
        let cx = glass_center_x(i);
        if (x - cx).abs() <= strip_half {
            return Some(i);
        }
    }
    None
}

/// Point for the title text (centered horizontally by the caller).
pub fn title_y() -> f32 {
    24.0
}

/// Point for the instruction/status text.
pub fn status_y() -> f32 {
    table_y() + 42.0
}

/// Point for the help line at the bottom.
pub fn help_pos() -> Vec2 {
    Vec2::new(WINDOW_WIDTH / 2.0, WINDOW_HEIGHT - 18.0)
}
