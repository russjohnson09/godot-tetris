//! Layout constants for the math quiz front-end.

use ggez::glam::Vec2;

/// Window width in logical pixels.
pub const WINDOW_WIDTH: f32 = 800.0;
/// Window height in logical pixels.
pub const WINDOW_HEIGHT: f32 = 520.0;

/// Y of the title line.
pub fn title_y() -> f32 {
    36.0
}

/// Y of the HUD line (score / streak / progress / level).
pub fn hud_y() -> f32 {
    86.0
}

/// Y of the big question text.
pub fn question_y() -> f32 {
    190.0
}

/// Top-left corner of the answer box.
pub fn answer_box_top_left() -> Vec2 {
    Vec2::new(WINDOW_WIDTH / 2.0 - 140.0, 290.0)
}

/// Size of the answer box.
pub fn answer_box_size() -> Vec2 {
    Vec2::new(280.0, 64.0)
}

/// Y of the feedback line (below the answer box).
pub fn feedback_y() -> f32 {
    380.0
}

/// Y of the help line at the bottom.
pub fn help_y() -> f32 {
    WINDOW_HEIGHT - 24.0
}

/// Center X of the window.
pub fn center_x() -> f32 {
    WINDOW_WIDTH / 2.0
}
