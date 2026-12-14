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

/// Vertical centres (pixels) of the start-menu rows. Rendering
/// (`render::draw_menu`) and mouse hit testing (`menu_hit` below)
/// both use these constants so the clickable rows can never drift
/// from the drawn rows.
pub const MENU_RED_Y: f32 = 182.0;
pub const MENU_BLACK_Y: f32 = 226.0;
pub const MENU_NAME_Y: f32 = 280.0;
pub const MENU_SESSION_Y: f32 = 324.0;
pub const MENU_HOST_Y: f32 = 374.0;
pub const MENU_JOIN_Y: f32 = 410.0;
pub const MENU_START_Y: f32 = 452.0;
/// Half-height of a clickable menu row band.
const MENU_ROW_HALF_HEIGHT: f32 = 20.0;
/// Clickable menu rows span most of the window width (the rows are
/// centred text, so any x in this range counts as "on the row").
const MENU_ROW_MIN_X: f32 = 60.0;
const MENU_ROW_MAX_X: f32 = WINDOW_WIDTH - 60.0;

/// A clickable row of the start menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuHit {
    /// The "your name" text field row: clicking selects it for typing.
    Name,
    /// The "session to join" text field row: clicking selects it.
    Session,
    /// The "[H] Host…" action row.
    Host,
    /// The "[J] Join…" action row.
    Join,
    /// The "[Enter] Start local game" action row.
    StartLocal,
}

/// The menu row containing `point`, if it lies on one. The Red/Black
/// toggle rows are keyboard-only (`1`/`2`, as before) and deliberately
/// not returned here, so a click on them is a simple deselect.
pub fn menu_hit(point: (f32, f32)) -> Option<MenuHit> {
    if !(MENU_ROW_MIN_X..=MENU_ROW_MAX_X).contains(&point.0) {
        return None;
    }
    let rows = [
        (MENU_NAME_Y, MenuHit::Name),
        (MENU_SESSION_Y, MenuHit::Session),
        (MENU_HOST_Y, MenuHit::Host),
        (MENU_JOIN_Y, MenuHit::Join),
        (MENU_START_Y, MenuHit::StartLocal),
    ];
    rows.into_iter()
        .find(|(y, _)| (point.1 - *y).abs() <= MENU_ROW_HALF_HEIGHT)
        .map(|(_, hit)| hit)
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
