//! Tile grid encoding shared by the core and the Godot front-end.
//!
//! Levels are stored as a flat `Vec<Cell>` in row-major order. The
//! front-end maps each cell to a sprite and decides which cells are
//! solid; the ASCII level format distinguishes terrain (`#`), tech
//! platforms (`=`), and empty space, and this module owns the
//! conversion so both sides agree on the encoding.

/// World tile size in pixels. All sprites and physics are tuned
/// against this; the Godot project uses the same value.
pub const TILE_SIZE: u32 = 16;

/// One grid cell.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Cell {
    /// Empty air.
    Empty = 0,
    /// Terrain block (dirt/grass auto-tiled by the renderer).
    Terrain = 1,
    /// Tech/metal block (always rendered as the stone tile).
    Stone = 2,
}

impl Cell {
    /// Raw byte stored in the level grid / sent to Godot.
    pub fn to_byte(self) -> u8 {
        self as u8
    }

    /// Inverse of [`Cell::to_byte`]; unknown bytes map to `Empty`
    /// so a corrupt grid degrades to open space rather than
    /// panicking inside the engine.
    pub fn from_byte(byte: u8) -> Self {
        match byte {
            1 => Cell::Terrain,
            2 => Cell::Stone,
            _ => Cell::Empty,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_byte_uses_the_documented_encoding() {
        assert_eq!(Cell::Empty.to_byte(), 0);
        assert_eq!(Cell::Terrain.to_byte(), 1);
        assert_eq!(Cell::Stone.to_byte(), 2);
    }

    #[test]
    fn from_byte_decodes_known_values() {
        assert_eq!(Cell::from_byte(0), Cell::Empty);
        assert_eq!(Cell::from_byte(1), Cell::Terrain);
        assert_eq!(Cell::from_byte(2), Cell::Stone);
    }

    #[test]
    fn from_byte_maps_unknown_values_to_empty() {
        for byte in [3u8, 100, 255] {
            assert_eq!(Cell::from_byte(byte), Cell::Empty);
        }
    }

    #[test]
    fn byte_round_trip_preserves_every_cell() {
        for cell in [Cell::Empty, Cell::Terrain, Cell::Stone] {
            assert_eq!(Cell::from_byte(cell.to_byte()), cell);
        }
    }
}
