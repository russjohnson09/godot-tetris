//! Star-board geometry: cube-to-screen mapping and hit testing.

use chinese_checkers_core::{Cube, all_holes};

pub const WINDOW_WIDTH: f32 = 980.0;
pub const WINDOW_HEIGHT: f32 = 920.0;

/// Pixel spacing between neighbouring holes.
pub const SPACING: f32 = 30.0;
/// Screen position of the centre hole.
pub const CENTER: (f32, f32) = (WINDOW_WIDTH / 2.0, 478.0);
/// Radius of a drawn hole.
pub const HOLE_RADIUS: f32 = 13.0;

pub fn hole_center(cube: Cube) -> (f32, f32) {
    let (sx, sy) = cube.to_screen();
    (CENTER.0 + sx * SPACING, CENTER.1 + sy * SPACING)
}

/// Nearest hole within ~a hole radius + a little slack, if any.
pub fn hit_test(point: (f32, f32)) -> Option<Cube> {
    let mut best: Option<(Cube, f32)> = None;
    for hole in all_holes() {
        let (cx, cy) = hole_center(hole);
        let dist = (point.0 - cx).powi(2) + (point.1 - cy).powi(2);
        if best.is_none_or(|(_, d)| dist < d) {
            best = Some((hole, dist));
        }
    }
    match best {
        Some((hole, dist)) if dist <= (SPACING * 0.55).powi(2) => Some(hole),
        _ => None,
    }
}
