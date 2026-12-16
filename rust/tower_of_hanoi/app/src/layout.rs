//! Board geometry and hit testing for Tower of Hanoi.
//!
//! Three pegs are spaced evenly across the window. Each peg has a
//! vertical pole and a base. Disks are drawn as rounded rectangles
//! centered on their peg, stacked from the base upward.

use ggez::glam::Vec2;

/// Window width in logical pixels.
pub const WINDOW_WIDTH: f32 = 900.0;
/// Window height in logical pixels.
pub const WINDOW_HEIGHT: f32 = 600.0;

/// Horizontal center positions for the three pegs.
pub fn peg_center_x(peg: usize) -> f32 {
    let spacing = WINDOW_WIDTH / 4.0;
    spacing * (peg as f32 + 1.0)
}

/// Y coordinate of the base (where disks rest).
pub fn base_y() -> f32 {
    WINDOW_HEIGHT - 100.0
}

/// Y coordinate of the top of the peg pole.
pub fn peg_top_y() -> f32 {
    120.0
}

/// Height of each disk.
pub const DISK_HEIGHT: f32 = 28.0;
/// Vertical gap between stacked disks.
pub const DISK_GAP: f32 = 4.0;

/// Width of a disk given its size (1 = smallest).
/// Disk 1 is narrowest, larger disks are wider.
pub fn disk_width(disk: u8, num_disks: u8) -> f32 {
    // Base width for smallest disk, scaling up for larger disks
    let min_width = 50.0;
    let max_width = 180.0;
    if num_disks <= 1 {
        min_width
    } else {
        let ratio = (disk - 1) as f32 / (num_disks - 1) as f32;
        min_width + ratio * (max_width - min_width)
    }
}

/// Returns the vertical center Y for a disk at a given stack position.
/// `stack_index` is 0 for bottom disk, increasing upward.
pub fn disk_center_y(stack_index: usize) -> f32 {
    base_y() - DISK_HEIGHT / 2.0 - (stack_index as f32) * (DISK_HEIGHT + DISK_GAP)
}

/// Hit test: which peg (if any) contains the point (x, y)?
pub fn peg_at(x: f32, y: f32) -> Option<usize> {
    // Pegs occupy vertical strips centered on each peg_x
    let strip_half = 100.0;
    let top = peg_top_y() - 20.0;
    let bottom = base_y() + 30.0;

    if y < top || y > bottom {
        return None;
    }

    for peg in 0..3 {
        let cx = peg_center_x(peg);
        if (x - cx).abs() <= strip_half {
            return Some(peg);
        }
    }
    None
}

/// Rectangle for a disk centered at (cx, cy) with given width/height.
pub fn disk_rect(cx: f32, cy: f32, width: f32) -> (f32, f32, f32, f32) {
    (cx - width / 2.0, cy - DISK_HEIGHT / 2.0, width, DISK_HEIGHT)
}

/// Color for a disk based on its size. Use a gradient from cool to warm.
pub fn disk_color(disk: u8, num_disks: u8) -> (u8, u8, u8) {
    if num_disks <= 1 {
        return (220, 80, 80);
    }
    let ratio = (disk - 1) as f32 / (num_disks - 1) as f32;
    // Interpolate from teal (small) to orange-red (large)
    let r = (70.0 + ratio * 180.0) as u8;
    let g = (180.0 - ratio * 100.0) as u8;
    let b = (200.0 - ratio * 150.0) as u8;
    (r, g, b)
}

/// Point for help text at the bottom.
pub fn help_pos() -> Vec2 {
    Vec2::new(WINDOW_WIDTH / 2.0, WINDOW_HEIGHT - 20.0)
}
