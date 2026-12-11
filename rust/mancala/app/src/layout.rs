//! Board geometry: window size, pit/store positions, hit tests.
//! Rendering and input both go through these helpers so the visual
//! layout and clickable regions can never drift apart.
//!
//! Board diagram (pit indices increase counterclockwise):
//!
//! ```text
//!   North store [13]     12  11  10   9   8   7     (top row)
//!   South store [6]       0   1   2   3   4   5     (bottom row)
//! ```

use mancala_core::{PITS_PER_SIDE, Player};

pub const WINDOW_WIDTH: f32 = 960.0;
pub const WINDOW_HEIGHT: f32 = 560.0;

/// Top-left corner and size of the wooden board panel.
pub const BOARD_X: f32 = 40.0;
pub const BOARD_Y: f32 = 100.0;
pub const BOARD_WIDTH: f32 = 880.0;
pub const BOARD_HEIGHT: f32 = 340.0;

/// Center Y of the top (North) and bottom (South) pit rows.
pub const NORTH_ROW_Y: f32 = 185.0;
pub const SOUTH_ROW_Y: f32 = 355.0;
/// Center Y of both stores (midway between the rows).
pub const STORE_CENTER_Y: f32 = 270.0;

/// X of the first pit column and the spacing between columns.
const FIRST_COLUMN_X: f32 = 250.0;
const COLUMN_SPACING: f32 = 92.0;

/// Radius of a pit circle; hit tests allow a little slack.
pub const PIT_RADIUS: f32 = 40.0;
const HIT_SLACK: f32 = 8.0;

/// Store ellipse radii (stores are tall ovals at the board ends).
pub const STORE_RADIUS_X: f32 = 55.0;
pub const STORE_RADIUS_Y: f32 = 150.0;

/// Center X of the North (left) and South (right) stores.
const NORTH_STORE_X: f32 = 115.0;
const SOUTH_STORE_X: f32 = 845.0;

fn column_x(column: usize) -> f32 {
    FIRST_COLUMN_X + column as f32 * COLUMN_SPACING
}

/// Center of a playable pit (`0..6` or `7..13`). South pits run
/// left-to-right along the bottom; North pits run left-to-right
/// `12..7` along the top, so the pit across from South pit `j` is
/// directly above it.
pub fn pit_center(pit: usize) -> (f32, f32) {
    debug_assert!(pit < 14 && !Player::is_store(pit));
    if pit < PITS_PER_SIDE {
        (column_x(pit), SOUTH_ROW_Y)
    } else {
        (column_x(12 - pit), NORTH_ROW_Y)
    }
}

/// Center of a player's store ellipse.
pub fn store_center(player: Player) -> (f32, f32) {
    let x = match player {
        Player::North => NORTH_STORE_X,
        Player::South => SOUTH_STORE_X,
    };
    (x, STORE_CENTER_Y)
}

/// Center of any board index (`0..14`): a pit or a store. Sowing
/// visits stores as well as pits, so the moving hand aims with this.
pub fn index_center(index: usize) -> (f32, f32) {
    debug_assert!(index < 14);
    match index {
        i if i == Player::South.store() => store_center(Player::South),
        i if i == Player::North.store() => store_center(Player::North),
        _ => pit_center(index),
    }
}

/// The playable pit whose circle contains `point`, if any. Stores
/// are never clickable.
pub fn hit_test(point: (f32, f32)) -> Option<usize> {
    Player::South
        .pit_range()
        .chain(Player::North.pit_range())
        .find(|&pit| {
            let (cx, cy) = pit_center(pit);
            let dx = point.0 - cx;
            let dy = point.1 - cy;
            dx * dx + dy * dy <= (PIT_RADIUS + HIT_SLACK).powi(2)
        })
}
