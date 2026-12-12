//! Board/rack geometry and hit testing.

use scrabble_core::BOARD_SIZE;

pub const WINDOW_WIDTH: f32 = 980.0;
pub const WINDOW_HEIGHT: f32 = 900.0;

/// Edge length of one board cell.
pub const CELL_SIZE: f32 = 56.0;
/// Top-left corner of the 15x15 board.
pub const BOARD_X: f32 = (WINDOW_WIDTH - CELL_SIZE * BOARD_SIZE as f32) / 2.0;
pub const BOARD_Y: f32 = 70.0;
/// Rack tile size.
pub const RACK_TILE: f32 = 52.0;
/// Top edge of the rack row.
pub const RACK_Y: f32 = 800.0;

pub fn cell_center(x: usize, y: usize) -> (f32, f32) {
    (
        BOARD_X + x as f32 * CELL_SIZE + CELL_SIZE / 2.0,
        BOARD_Y + y as f32 * CELL_SIZE + CELL_SIZE / 2.0,
    )
}

pub fn hit_test_board(point: (f32, f32)) -> Option<(usize, usize)> {
    let x = ((point.0 - BOARD_X) / CELL_SIZE) as i32;
    let y = ((point.1 - BOARD_Y) / CELL_SIZE) as i32;
    if (0..BOARD_SIZE as i32).contains(&x) && (0..BOARD_SIZE as i32).contains(&y) {
        Some((x as usize, y as usize))
    } else {
        None
    }
}

pub fn rack_tile_center(index: usize) -> (f32, f32) {
    let total = 7.0 * RACK_TILE + 6.0 * 8.0;
    let start_x = (WINDOW_WIDTH - total) / 2.0;
    (
        start_x + index as f32 * (RACK_TILE + 8.0) + RACK_TILE / 2.0,
        RACK_Y + RACK_TILE / 2.0,
    )
}

pub fn hit_test_rack(point: (f32, f32)) -> Option<usize> {
    for index in 0..7 {
        let (cx, cy) = rack_tile_center(index);
        if (point.0 - cx).abs() <= RACK_TILE / 2.0 && (point.1 - cy).abs() <= RACK_TILE / 2.0 {
            return Some(index);
        }
    }
    None
}
