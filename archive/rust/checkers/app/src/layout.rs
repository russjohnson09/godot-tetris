//! Board geometry: window size, square positions, hit tests.
//! Rendering and input both go through these helpers so the visual
//! layout and clickable regions can never drift apart.

use checkers_core::{BOARD_SIZE, Color};

pub const WINDOW_WIDTH: f32 = 880.0;
pub const WINDOW_HEIGHT: f32 = 720.0;

/// Edge length of one board square in pixels.
pub const CELL_SIZE: f32 = 64.0;
/// Top-left corner of the 8x8 board.
pub const BOARD_X: f32 = (WINDOW_WIDTH - CELL_SIZE * BOARD_SIZE as f32) / 2.0;
pub const BOARD_Y: f32 = 96.0;

/// Which side of the board is at the bottom of the window.
///
/// Board coordinates are always logical `(file, rank)` (rank 0 is
/// Dark's home side); orientation is purely a presentation/input
/// mapping — the core rules and the network wire format
/// (`move <ff> <fr> <tf> <tr>`) never change with it. Local games
/// and a networked Light player see Light at the bottom; a networked
/// Dark player sees the board rotated 180°, so Dark is at the
/// bottom from their side of the table (both axes flip, which also
/// keeps a light square on the player's right-hand corner).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    /// Logical rank/file increase downward/rightward (Light's view).
    LightBottom,
    /// Board rotated 180° (Dark's view): Dark at the bottom.
    DarkBottom,
}

impl Orientation {
    /// The orientation for a player: Dark only when this process
    /// is playing Dark. `None` (local game) is Light's view, as
    /// before — in a local/hot-seat game both players share the
    /// one screen, with Light at the bottom (Dark moves first).
    pub fn for_local_color(local_color: Option<Color>) -> Orientation {
        match local_color {
            Some(Color::Dark) => Orientation::DarkBottom,
            Some(Color::Light) | None => Orientation::LightBottom,
        }
    }

    /// Map a logical square to the display square (`file`, `rank`
    /// counting from the window's top-left) it is drawn in.
    pub fn display_square(self, square: (usize, usize)) -> (usize, usize) {
        match self {
            Orientation::LightBottom => square,
            Orientation::DarkBottom => (BOARD_SIZE - 1 - square.0, BOARD_SIZE - 1 - square.1),
        }
    }

    /// Map a display square back to the logical square shown there.
    /// The 180° rotation is its own inverse, so this is the same
    /// mapping as [`Self::display_square`].
    pub fn logical_square(self, display: (usize, usize)) -> (usize, usize) {
        self.display_square(display)
    }
}

/// Center of logical square `(file, rank)` under `orientation`
/// (in Light's orientation, rank 0 is at the top, Dark's side).
pub fn square_center_oriented(square: (usize, usize), orientation: Orientation) -> (f32, f32) {
    let (file, rank) = orientation.display_square(square);
    (
        BOARD_X + file as f32 * CELL_SIZE + CELL_SIZE / 2.0,
        BOARD_Y + rank as f32 * CELL_SIZE + CELL_SIZE / 2.0,
    )
}

/// Vertical centres (pixels) of the start-menu rows. Rendering
/// (`render::draw_menu`) and mouse hit testing (`menu_hit` below)
/// both use these constants so the clickable rows can never drift
/// from the drawn rows. The name/email/password/session fields
/// and the sign-in/host/join actions used to be rows here; they
/// now live in the egui popup (`online_popup`), leaving the menu
/// with the online-play opener, a sign-in status line, and the
/// local-game start.
pub const MENU_RED_Y: f32 = 166.0;
pub const MENU_BLACK_Y: f32 = 206.0;
pub const MENU_ONLINE_Y: f32 = 254.0;
pub const MENU_SIGNED_IN_Y: f32 = 294.0;
pub const MENU_START_Y: f32 = 340.0;
/// Half-height of a clickable menu row band.
const MENU_ROW_HALF_HEIGHT: f32 = 17.0;
/// Clickable menu rows span most of the window width (the rows are
/// centred text, so any x in this range counts as "on the row").
const MENU_ROW_MIN_X: f32 = 60.0;
const MENU_ROW_MAX_X: f32 = WINDOW_WIDTH - 60.0;

/// A clickable row of the start menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuHit {
    /// The "[O] Online play…" row (and the sign-in status row
    /// under it): clicking opens the egui popup where the name,
    /// session, email/password and host/join controls live.
    Online,
    /// The "[Enter] Start local game" action row.
    StartLocal,
}

/// The menu row containing `point`, if it lies on one. The Light/Dark
/// toggle rows are keyboard-only (`1`/`2`, as before) and deliberately
/// not returned here, so a click on them is a simple deselect.
pub fn menu_hit(point: (f32, f32)) -> Option<MenuHit> {
    if !(MENU_ROW_MIN_X..=MENU_ROW_MAX_X).contains(&point.0) {
        return None;
    }
    let rows = [
        (MENU_ONLINE_Y, MenuHit::Online),
        (MENU_SIGNED_IN_Y, MenuHit::Online),
        (MENU_START_Y, MenuHit::StartLocal),
    ];
    rows.into_iter()
        .find(|(y, _)| (point.1 - *y).abs() <= MENU_ROW_HALF_HEIGHT)
        .map(|(_, hit)| hit)
}

/// The logical square shown at `point` under `orientation`, if it
/// lies on the board: the display square at the point, mapped back
/// through the orientation. This is the exact inverse of
/// [`square_center_oriented`], so what is drawn is what is clicked
/// in either orientation.
pub fn hit_test_oriented(point: (f32, f32), orientation: Orientation) -> Option<(usize, usize)> {
    let file = ((point.0 - BOARD_X) / CELL_SIZE) as i32;
    let rank = ((point.1 - BOARD_Y) / CELL_SIZE) as i32;
    if (0..BOARD_SIZE as i32).contains(&file) && (0..BOARD_SIZE as i32).contains(&rank) {
        Some(orientation.logical_square((file as usize, rank as usize)))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_follows_the_local_colour() {
        assert_eq!(Orientation::for_local_color(None), Orientation::LightBottom);
        assert_eq!(
            Orientation::for_local_color(Some(Color::Light)),
            Orientation::LightBottom
        );
        assert_eq!(
            Orientation::for_local_color(Some(Color::Dark)),
            Orientation::DarkBottom
        );
    }

    #[test]
    fn dark_bottom_puts_dark_home_ranks_at_the_bottom() {
        // Logical rank 0 (Dark's home rank) is the bottom display
        // row; logical rank 7 (Light's) is the top row.
        let dark = Orientation::DarkBottom;
        assert_eq!(dark.display_square((0, 0)), (7, 7));
        assert_eq!(dark.display_square((3, 2)).1, 5);
        assert_eq!(dark.display_square((0, 7)), (7, 0));
        // Light's view is unchanged.
        assert_eq!(Orientation::LightBottom.display_square((0, 0)), (0, 0));
        // The rotation keeps a light square ((file+rank) even) on
        // the player's bottom-right corner: display (7, 7) is the
        // logical (0, 0) square.
        let logical = dark.logical_square((7, 7));
        assert_eq!(logical, (0, 0));
        assert_eq!((logical.0 + logical.1) % 2, 0);
    }

    #[test]
    fn centre_and_hit_test_are_inverses_in_both_orientations() {
        for orientation in [Orientation::LightBottom, Orientation::DarkBottom] {
            for file in 0..BOARD_SIZE {
                for rank in 0..BOARD_SIZE {
                    let center = square_center_oriented((file, rank), orientation);
                    assert_eq!(
                        hit_test_oriented(center, orientation),
                        Some((file, rank)),
                        "{orientation:?} square ({file}, {rank})"
                    );
                }
            }
            // Points off the board miss in either orientation.
            assert_eq!(hit_test_oriented((0.0, 0.0), orientation), None);
            assert_eq!(
                hit_test_oriented((WINDOW_WIDTH - 1.0, WINDOW_HEIGHT - 1.0), orientation),
                None
            );
        }
    }
}
