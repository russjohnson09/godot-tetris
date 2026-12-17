/// Zones that can be clicked in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Zone {
    Stock,
    Waste,
    /// A column in the pyramid.
    Tableau { col: usize },
}

/// Constants for the app layout.
pub const WINDOW_WIDTH: f32 = 840.0;
pub const WINDOW_HEIGHT: f32 = 700.0;
pub const CARD_WIDTH: f32 = 78.0;
pub const CARD_HEIGHT: f32 = 106.0;
const PILE_Y: f32 = 532.0;
pub const STOCK_POS: (f32, f32) = (WINDOW_WIDTH / 2.0 - CARD_WIDTH - 16.0, PILE_Y);
pub const WASTE_POS: (f32, f32) = (WINDOW_WIDTH / 2.0 + 16.0, PILE_Y);

/// Returns the zone at the given point (if any).
pub fn hit_test(point: (f32, f32)) -> Option<Zone> {
    let (x, y) = point;
    // Stock zone
    let (sx, sy) = STOCK_POS;
    if x >= sx && x < sx + CARD_WIDTH && y >= sy && y < sy + CARD_HEIGHT {
        return Some(Zone::Stock);
    }
    // Waste zone
    let (wx, wy) = WASTE_POS;
    if x >= wx && x < wx + CARD_WIDTH && y >= wy && y < wy + CARD_HEIGHT {
        return Some(Zone::Waste);
    }
    None
}