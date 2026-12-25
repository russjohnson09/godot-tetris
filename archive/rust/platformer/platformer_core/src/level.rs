//! Level data: ASCII-authored tile grids plus spawn/entity markers.
//!
//! ASCII legend (one char per tile):
//!   `#`  terrain block (auto-tiled to grass/dirt by the renderer)
//!   `=`  tech/stone block (floating platforms, always stone)
//!   `P`  player spawn (must sit on empty ground)
//!   `1`  enemy kind 1 (walker)
//!   `2`  enemy kind 2 (fast walker)
//!   `3`  enemy kind 3 (flyer)
//!   `4`  enemy kind 4 (hopper)
//!   `H`  horizontal moving platform, centred on the marker
//!   `V`  vertical moving platform, centred on the marker
//!   `>`  level goal
//!   anything else is empty space
//!
//! Rows may be ragged; they are padded with empty cells to the
//! widest row so levels stay easy to author.

use crate::tiles::Cell;

/// Marker kind for a horizontally travelling platform (`H`).
pub const PLATFORM_HORIZONTAL: u8 = 1;
/// Marker kind for a vertically travelling platform (`V`).
pub const PLATFORM_VERTICAL: u8 = 2;
/// How far a platform travels each way from its centre, in tiles.
/// The Godot front-end (`moving_platform.gd`) uses the same travel
/// distance — keep the two in sync.
pub const PLATFORM_TRAVEL_TILES: u32 = 2;
/// Cells checked each side of an `H` marker: travel (2) plus half
/// the platform body (1.5) plus a safety margin. Every cell in the
/// swept band must be open air or the platform clips terrain.
pub const PLATFORM_SWEEP_COLS: i64 = 4;
/// Same idea for `V`: travel (2) plus half the platform height and
/// a safety margin, checked along the marker's column.
pub const PLATFORM_SWEEP_ROWS: i64 = 3;

/// Where an enemy starts, in tile coordinates.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct EnemySpawn {
    /// Sprite/behaviour variant: 1-4 (indexes `enemy1.png` through
    /// `enemy4.png`; kinds 3/4 are generated sprites).
    pub kind: u8,
    /// Tile column.
    pub col: u32,
    /// Tile row.
    pub row: u32,
}

/// Where a moving platform is centred, in tile coordinates.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct PlatformSpawn {
    /// Travel axis: [`PLATFORM_HORIZONTAL`] or [`PLATFORM_VERTICAL`].
    pub kind: u8,
    /// Tile column.
    pub col: u32,
    /// Tile row.
    pub row: u32,
}

/// A playable level: tile grid plus gameplay markers.
#[derive(Clone, Debug)]
pub struct Level {
    /// Grid width in tiles.
    pub width: u32,
    /// Grid height in tiles.
    pub height: u32,
    /// Row-major cells, `width * height` entries.
    pub cells: Vec<Cell>,
    /// Player spawn in tile coordinates.
    pub player_spawn: (u32, u32),
    /// Enemy spawn points.
    pub enemies: Vec<EnemySpawn>,
    /// Moving platform centres.
    pub platforms: Vec<PlatformSpawn>,
    /// Goal position in tile coordinates.
    pub goal: (u32, u32),
}

impl Level {
    /// Empty 0x0 level used as the fallback when a hand-authored
    /// level fails to parse; `validate()` reports it as broken.
    fn empty() -> Self {
        Level {
            width: 0,
            height: 0,
            cells: Vec::new(),
            player_spawn: (0, 0),
            enemies: Vec::new(),
            platforms: Vec::new(),
            goal: (0, 0),
        }
    }

    /// Cell at tile `(col, row)`; out-of-bounds reads as `Empty`
    /// (the world edge is open air — pits kill).
    pub fn cell(&self, col: u32, row: u32) -> Cell {
        if col >= self.width || row >= self.height {
            return Cell::Empty;
        }
        self.cells[(row * self.width + col) as usize]
    }

    /// Whether the cell is solid terrain or stone.
    pub fn is_solid(&self, col: u32, row: u32) -> bool {
        matches!(self.cell(col, row), Cell::Terrain | Cell::Stone)
    }

    /// Structural problems with the level (missing markers,
    /// markers inside solid cells, spawn/goal without ground
    /// below). Returns an empty vec when the level is sane.
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();

        if self.player_spawn.0 >= self.width || self.player_spawn.1 >= self.height {
            problems.push("player spawn is outside the grid".to_string());
        } else if self.is_solid(self.player_spawn.0, self.player_spawn.1) {
            problems.push("player spawn is inside a solid cell".to_string());
        }

        if self.goal.0 >= self.width || self.goal.1 >= self.height {
            problems.push("goal is outside the grid".to_string());
        } else if self.is_solid(self.goal.0, self.goal.1) {
            problems.push("goal is inside a solid cell".to_string());
        }

        for enemy in &self.enemies {
            if self.is_solid(enemy.col, enemy.row) {
                problems.push(format!(
                    "enemy kind {} at ({},{}) is inside a solid cell",
                    enemy.kind, enemy.col, enemy.row
                ));
            }
        }

        // A platform sweeps a fixed band around its centre cell;
        // every cell it passes through must be open air or the
        // platform visibly clips terrain mid-travel.
        for platform in &self.platforms {
            let horizontal = match platform.kind {
                PLATFORM_HORIZONTAL => true,
                PLATFORM_VERTICAL => false,
                other => {
                    problems.push(format!(
                        "platform at ({},{}) has unknown kind {other}",
                        platform.col, platform.row
                    ));
                    continue;
                }
            };
            let span = if horizontal {
                PLATFORM_SWEEP_COLS
            } else {
                PLATFORM_SWEEP_ROWS
            };
            for offset in -span..=span {
                let (col, row) = if horizontal {
                    (platform.col as i64 + offset, platform.row as i64)
                } else {
                    (platform.col as i64, platform.row as i64 + offset)
                };
                // Out-of-bounds cells read as Empty, so a negative
                // col/row cast to u32 simply misses the grid.
                if self.is_solid(col as u32, row as u32) {
                    problems.push(format!(
                        "platform kind {} at ({},{}) sweeps into solid cell ({},{})",
                        platform.kind, platform.col, platform.row, col, row
                    ));
                }
            }
        }

        // Spawn and goal need floor within a few tiles below or the
        // player/enemy falls out of the world on frame one.
        for (label, (col, row)) in [("player spawn", self.player_spawn), ("goal", self.goal)] {
            if col < self.width
                && row < self.height
                && !(1..=4).any(|dy| self.is_solid(col, row + dy))
            {
                problems.push(format!("{label} has no ground within 4 tiles below"));
            }
        }

        problems
    }
}

/// Parse an ASCII level into a [`Level`]. Rows are padded with
/// spaces to the widest row. Returns `Err` only if the level has
/// no `P` or no `>` marker.
pub fn from_ascii(rows: &[&str]) -> Result<Level, String> {
    let height = rows.len() as u32;
    let width = rows
        .iter()
        .map(|row| row.chars().count() as u32)
        .max()
        .unwrap_or(0);

    let mut cells = vec![Cell::Empty; (width * height) as usize];
    let mut player_spawn = None;
    let mut goal = None;
    let mut enemies = Vec::new();
    let mut platforms = Vec::new();

    for (row_idx, row) in rows.iter().enumerate() {
        for (col_idx, ch) in row.chars().enumerate() {
            let col = col_idx as u32;
            let row_u = row_idx as u32;
            match ch {
                '#' => cells[(row_u * width + col) as usize] = Cell::Terrain,
                '=' => cells[(row_u * width + col) as usize] = Cell::Stone,
                'P' => player_spawn = Some((col, row_u)),
                '>' => goal = Some((col, row_u)),
                '1'..='4' => enemies.push(EnemySpawn {
                    kind: ch as u8 - b'0',
                    col,
                    row: row_u,
                }),
                'H' | 'V' => platforms.push(PlatformSpawn {
                    kind: if ch == 'H' {
                        PLATFORM_HORIZONTAL
                    } else {
                        PLATFORM_VERTICAL
                    },
                    col,
                    row: row_u,
                }),
                _ => {}
            }
        }
    }

    let player_spawn = player_spawn.ok_or_else(|| "level has no 'P' player spawn".to_string())?;
    let goal = goal.ok_or_else(|| "level has no '>' goal".to_string())?;

    Ok(Level {
        width,
        height,
        cells,
        player_spawn,
        enemies,
        platforms,
        goal,
    })
}

/// Level 1: "Overgrowth" — a jungle-run level that teaches run,
/// jump gaps, the stone platforms, moving platforms (`H` ferries
/// the first and widest pits, `V` lifts to the sky ledge beside
/// the goal), and all four enemy kinds before the goal.
pub fn level_1() -> Level {
    from_ascii(&[
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                                            ",
        "                                                                                                                          =====             ",
        "                                                                             3                                      3                       ",
        "                              3                                                           =====                                             ",
        "                                        =====                                               2       1    ===    =====                       ",
        "                                   ===       2       4 1   ===    =====          === ####################         2 4   1     V             ",
        "   P             H    1       4        ####################         2       H        ####################    ################           >   ",
        "################    ###############    ####################    ##################    ####################    ################    ###########",
        "################    ###############    ####################    ##################    ####################    ################    ###########",
        "################    ###############    ####################    ##################    ####################    ################    ###########",
    ])
    // The ASCII above is hand-authored; the unit tests assert it
    // parses and validates, so a parse failure here is a bug the
    // test suite catches. Falling back to an empty level keeps the
    // game bootable (and `validate()` reports the breakage)
    // instead of panicking inside the engine.
    .unwrap_or_else(|_| Level::empty())
}

/// All shipped levels, in order.
pub fn all_levels() -> Vec<Level> {
    vec![level_1()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_1_parses_and_validates() {
        let level = level_1();
        let problems = level.validate();
        assert!(problems.is_empty(), "level_1 problems: {problems:?}");
    }

    #[test]
    fn grid_dimensions_are_consistent() {
        let level = level_1();
        assert_eq!(level.cells.len(), (level.width * level.height) as usize);
    }

    #[test]
    fn markers_are_on_expected_cells() {
        let level = level_1();
        assert_eq!(
            level.cell(level.player_spawn.0, level.player_spawn.1),
            Cell::Empty
        );
        assert_eq!(level.cell(level.goal.0, level.goal.1), Cell::Empty);
        assert!(!level.enemies.is_empty());
        for enemy in &level.enemies {
            assert!(matches!(enemy.kind, 1..=4));
        }
        assert!(!level.platforms.is_empty());
        for platform in &level.platforms {
            assert!(matches!(
                platform.kind,
                PLATFORM_HORIZONTAL | PLATFORM_VERTICAL
            ));
        }
    }

    #[test]
    fn level_1_has_both_platform_kinds() {
        let level = level_1();
        assert!(level
            .platforms
            .iter()
            .any(|platform| platform.kind == PLATFORM_HORIZONTAL));
        assert!(level
            .platforms
            .iter()
            .any(|platform| platform.kind == PLATFORM_VERTICAL));
    }

    #[test]
    fn platform_sweep_rejects_solid_cells() {
        // A platform boxed in by terrain sweeps into it.
        let blocked = from_ascii(&["###", "#H#", "###", "P>#", "###"]).unwrap();
        assert!(!blocked.validate().is_empty());
        // The same platform in open air validates clean.
        let clear = from_ascii(&["   ", " H ", "   ", "P>#", "###"]).unwrap();
        assert!(clear.validate().is_empty(), "{:?}", clear.validate());
    }

    #[test]
    fn out_of_bounds_reads_as_empty() {
        let level = level_1();
        assert_eq!(level.cell(level.width + 10, 0), Cell::Empty);
        assert_eq!(level.cell(0, level.height + 10), Cell::Empty);
    }

    #[test]
    fn from_ascii_requires_markers() {
        assert!(from_ascii(&["###", "#P#"]).is_err()); // no goal
        assert!(from_ascii(&["###", "#>#"]).is_err()); // no spawn
        assert!(from_ascii(&["#P#", "#>#"]).is_ok());
    }
}
