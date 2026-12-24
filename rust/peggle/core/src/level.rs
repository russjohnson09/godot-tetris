//! Level definitions: peg layouts and configurations.

use crate::peg::{Peg, PegColor};

/// Configuration for a level.
#[derive(Clone, Debug)]
pub struct LevelConfig {
    /// Number of balls available for this level.
    pub balls: usize,
    /// Play area width.
    pub width: f32,
    /// Play area height.
    pub height: f32,
}

impl Default for LevelConfig {
    fn default() -> Self {
        LevelConfig {
            balls: 10,
            width: 800.0,
            height: 600.0,
        }
    }
}

/// A level with its peg layout.
#[derive(Clone, Debug)]
pub struct Level {
    /// All pegs in this level.
    pub pegs: Vec<Peg>,
    /// Configuration for this level.
    pub config: LevelConfig,
}

impl Level {
    /// Create a new level from a configuration and peg list.
    pub fn new(config: LevelConfig, pegs: Vec<Peg>) -> Level {
        Level { pegs, config }
    }

    /// Count of orange pegs remaining.
    pub fn orange_remaining(&self) -> usize {
        self.pegs
            .iter()
            .filter(|p| p.is_active() && p.color == PegColor::Orange)
            .count()
    }

    /// Whether all orange pegs have been cleared.
    pub fn is_cleared(&self) -> bool {
        self.orange_remaining() == 0
    }

    /// Total orange pegs in the level.
    pub fn total_orange(&self) -> usize {
        self.pegs
            .iter()
            .filter(|p| p.color == PegColor::Orange)
            .count()
    }
}

/// Generate a simple level with a grid pattern of pegs.
pub fn generate_level(level_num: usize) -> Level {
    let config = LevelConfig {
        balls: 10,
        width: 800.0,
        height: 600.0,
    };

    let mut pegs = Vec::new();
    let mut id = 0;

    // Create a pattern based on level number
    match level_num % 3 {
        0 => {
            // Grid pattern
            for row in 0..5 {
                for col in 0..8 {
                    let x = 100.0 + col as f32 * 85.0;
                    let y = 180.0 + row as f32 * 70.0;
                    let color = if (row + col) % 7 == 0 {
                        PegColor::Orange
                    } else if (row * col) % 11 == 0 && row > 0 {
                        PegColor::Purple
                    } else if (row + col) % 13 == 0 {
                        PegColor::Green
                    } else {
                        PegColor::Blue
                    };
                    pegs.push(Peg::new(id, (x, y), color));
                    id += 1;
                }
            }
        }
        1 => {
            // Circle pattern
            let center = (400.0, 350.0);
            let radius = 180.0;
            for i in 0..24 {
                let angle = (i as f32 / 24.0) * std::f32::consts::TAU;
                let x = center.0 + radius * angle.cos();
                let y = center.1 + radius * angle.sin() * 0.8;
                let color = if i % 6 == 0 {
                    PegColor::Orange
                } else if i % 8 == 0 {
                    PegColor::Purple
                } else {
                    PegColor::Blue
                };
                pegs.push(Peg::new(id, (x, y), color));
                id += 1;
            }
            // Center pegs
            for row in 0..3 {
                for col in 0..3 {
                    let x = 340.0 + col as f32 * 60.0;
                    let y = 300.0 + row as f32 * 60.0;
                    let color = if row == 1 && col == 1 {
                        PegColor::Green
                    } else if (row + col) % 2 == 0 {
                        PegColor::Orange
                    } else {
                        PegColor::Blue
                    };
                    pegs.push(Peg::new(id, (x, y), color));
                    id += 1;
                }
            }
        }
        _ => {
            // Diamond pattern
            for row in 0..6 {
                let pegs_in_row = if row < 3 { row + 4 } else { 9 - row };
                let start_x = 400.0 - (pegs_in_row as f32 - 1.0) * 40.0;
                for col in 0..pegs_in_row {
                    let x = start_x + col as f32 * 80.0;
                    let y = 180.0 + row as f32 * 60.0;
                    let color = if (row + col) % 5 == 0 {
                        PegColor::Orange
                    } else if (row * 2 + col) % 9 == 0 {
                        PegColor::Purple
                    } else {
                        PegColor::Blue
                    };
                    pegs.push(Peg::new(id, (x, y), color));
                    id += 1;
                }
            }
        }
    }

    Level::new(config, pegs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_has_orange_pegs() {
        let level = generate_level(0);
        assert!(level.total_orange() > 0);
        assert_eq!(level.orange_remaining(), level.total_orange());
    }

    #[test]
    fn level_cleared_when_orange_gone() {
        let mut level = generate_level(0);
        for peg in &mut level.pegs {
            if peg.color == PegColor::Orange {
                peg.hit();
            }
        }
        assert!(level.is_cleared());
    }

    #[test]
    fn level_config_default_values() {
        let config = LevelConfig::default();
        assert_eq!(config.balls, 10);
        assert_eq!(config.width, 800.0);
        assert_eq!(config.height, 600.0);
    }

    #[test]
    fn level_new_stores_pegs_and_config() {
        let config = LevelConfig {
            balls: 3,
            width: 100.0,
            height: 100.0,
        };
        let level = Level::new(config, vec![Peg::new(0, (0.0, 0.0), PegColor::Blue)]);
        assert_eq!(level.pegs.len(), 1);
        assert_eq!(level.config.balls, 3);
    }

    #[test]
    fn circle_pattern_level() {
        let level = generate_level(1);
        // 24 pegs on the ring plus a 3x3 center cluster.
        assert_eq!(level.pegs.len(), 33);
        assert!(level.pegs.iter().any(|p| p.color == PegColor::Green));
        assert!(level.pegs.iter().any(|p| p.color == PegColor::Purple));
        assert!(level.total_orange() > 0);
    }

    #[test]
    fn diamond_pattern_level() {
        let level = generate_level(2);
        // Rows of 4, 5, 6, 6, 5, 4 pegs.
        assert_eq!(level.pegs.len(), 30);
        assert!(level.total_orange() > 0);
    }

    #[test]
    fn level_pattern_repeats_every_three() {
        let grid_a = generate_level(0);
        let grid_b = generate_level(3);
        assert_eq!(grid_a.pegs.len(), grid_b.pegs.len());
        assert_eq!(grid_a.pegs[0].pos, grid_b.pegs[0].pos);
    }
}
