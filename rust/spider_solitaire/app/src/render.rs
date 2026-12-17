use ggez::graphics::{Canvas, Color};
use crate::layout::Zone;

/// Presentation state beyond the rules: the selected card (first
/// half of a pair) and the zone under the mouse cursor.
#[derive(Clone, Copy, Debug, Default)]
#[allow(dead_code)]
pub struct GameView {
    pub selected: Option<usize>,
    pub selected_start: usize,
    pub hover: Option<Zone>,
}

pub fn window_bg() -> Color {
    ggez::graphics::Color::from_rgb(21, 60, 40)
}

/// Minimal stub for drawing the game state.
/// In a full implementation this would render the pyramid, stock, waste, etc.
pub fn draw_game(
    _ctx: &mut ggez::Context,
    _canvas: &mut Canvas,
    _game: &spider_solitaire_core::SpiderGame,
    _view: &GameView,
) -> ggez::GameResult {
    Ok(())
}
