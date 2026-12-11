//! Board geometry: window size, square positions, hit tests.
//! Rendering and input both go through these helpers so the visual
//! layout and clickable regions can never drift apart.

use checkers_core::BOARD_SIZE;

pub const WINDOW_WIDTH: f32 = 880.0;
pub const WINDOW_HEIGHT: f32 = 720.0;

/// Edge length of one board square in pixels.
pub const CELL_SIZE: f32 = 64.0;
/// Top-left corner of the 8x8 board.
pub const BOARD_X: f32 = (WINDOW_WIDTH - CELL_SIZE * BOARD_SIZE as f32) / 2.0;
pub const BOARD_Y: f32 = 96.0;

/// Center of square `(file, rank)` (rank 0 at the top, Black's side).
pub fn square_center(square: (usize, usize)) -> (f32, f32) {
    (
        BOARD_X + square.0 as f32 * CELL_SIZE + CELL_SIZE / 2.0,
        BOARD_Y + square.1 as f32 * CELL_SIZE + CELL_SIZE / 2.0,
    )
}

/// The square containing `point`, if it lies on the board.
pub fn hit_test(point: (f32, f32)) -> Option<(usize, usize)> {
    let file = ((point.0 - BOARD_X) / CELL_SIZE) as i32;
    let rank = ((point.1 - BOARD_Y) / CELL_SIZE) as i32;
    if (0..BOARD_SIZE as i32).contains(&file) && (0..BOARD_SIZE as i32).contains(&rank) {
        Some((file as usize, rank as usize))
    } else {
        None
    }
}
