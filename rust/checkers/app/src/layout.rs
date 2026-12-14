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
/// Black's home side); orientation is purely a presentation/input
/// mapping — the core rules and the network wire format
/// (`move <ff> <fr> <tf> <tr>`) never change with it. Local games
/// and a networked Red player see Red at the bottom; a networked
/// Black player sees the board rotated 180°, so Black is at the
/// bottom from their side of the table (both axes flip, which also
/// keeps a light square on the player's right-hand corner).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    /// Logical rank/file increase downward/rightward (Red's view).
    RedBottom,
    /// Board rotated 180° (Black's view): Black at the bottom.
    BlackBottom,
}

impl Orientation {
    /// The orientation for a player: Black only when this process
    /// is playing Black. `None` (local game) is Red's view, as
    /// before — in a local/hot-seat game both players share the
    /// one screen, with Red (the first mover) at the bottom.
    pub fn for_local_color(local_color: Option<Color>) -> Orientation {
        match local_color {
            Some(Color::Black) => Orientation::BlackBottom,
            Some(Color::Red) | None => Orientation::RedBottom,
        }
    }

    /// Map a logical square to the display square (`file`, `rank`
    /// counting from the window's top-left) it is drawn in.
    pub fn display_square(self, square: (usize, usize)) -> (usize, usize) {
        match self {
            Orientation::RedBottom => square,
            Orientation::BlackBottom => (BOARD_SIZE - 1 - square.0, BOARD_SIZE - 1 - square.1),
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
/// (in Red's orientation, rank 0 is at the top, Black's side).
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
/// from the drawn rows.
pub const MENU_RED_Y: f32 = 166.0;
pub const MENU_BLACK_Y: f32 = 206.0;
pub const MENU_NAME_Y: f32 = 254.0;
pub const MENU_EMAIL_Y: f32 = 294.0;
pub const MENU_PASSWORD_Y: f32 = 334.0;
pub const MENU_LOGIN_Y: f32 = 372.0;
pub const MENU_SESSION_Y: f32 = 412.0;
pub const MENU_HOST_Y: f32 = 452.0;
pub const MENU_JOIN_Y: f32 = 486.0;
pub const MENU_START_Y: f32 = 522.0;
/// Half-height of a clickable menu row band.
const MENU_ROW_HALF_HEIGHT: f32 = 17.0;
/// Clickable menu rows span most of the window width (the rows are
/// centred text, so any x in this range counts as "on the row").
const MENU_ROW_MIN_X: f32 = 60.0;
const MENU_ROW_MAX_X: f32 = WINDOW_WIDTH - 60.0;

/// A clickable row of the start menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuHit {
    /// The "your name" text field row: clicking selects it for typing.
    Name,
    /// The "email" text field row (Firebase sign-in).
    Email,
    /// The "password" text field row (Firebase sign-in, masked).
    Password,
    /// The "[L] Sign in…" action row.
    Login,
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
        (MENU_EMAIL_Y, MenuHit::Email),
        (MENU_PASSWORD_Y, MenuHit::Password),
        (MENU_LOGIN_Y, MenuHit::Login),
        (MENU_SESSION_Y, MenuHit::Session),
        (MENU_HOST_Y, MenuHit::Host),
        (MENU_JOIN_Y, MenuHit::Join),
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
pub fn hit_test_oriented(
    point: (f32, f32),
    orientation: Orientation,
) -> Option<(usize, usize)> {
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
        assert_eq!(Orientation::for_local_color(None), Orientation::RedBottom);
        assert_eq!(
            Orientation::for_local_color(Some(Color::Red)),
            Orientation::RedBottom
        );
        assert_eq!(
            Orientation::for_local_color(Some(Color::Black)),
            Orientation::BlackBottom
        );
    }

    #[test]
    fn black_bottom_puts_black_home_ranks_at_the_bottom() {
        // Logical rank 0 (Black's home rank) is the bottom display
        // row; logical rank 7 (Red's) is the top row.
        let black = Orientation::BlackBottom;
        assert_eq!(black.display_square((0, 0)), (7, 7));
        assert_eq!(black.display_square((3, 2)).1, 5);
        assert_eq!(black.display_square((0, 7)), (7, 0));
        // Red's view is unchanged.
        assert_eq!(Orientation::RedBottom.display_square((0, 0)), (0, 0));
        // The rotation keeps a light square ((file+rank) even) on
        // the player's bottom-right corner: display (7, 7) is the
        // logical (0, 0) square.
        let logical = black.logical_square((7, 7));
        assert_eq!(logical, (0, 0));
        assert_eq!((logical.0 + logical.1) % 2, 0);
    }

    #[test]
    fn centre_and_hit_test_are_inverses_in_both_orientations() {
        for orientation in [Orientation::RedBottom, Orientation::BlackBottom] {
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
                hit_test_oriented(
                    (WINDOW_WIDTH - 1.0, WINDOW_HEIGHT - 1.0),
                    orientation
                ),
                None
            );
        }
    }
}
