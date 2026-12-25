//! Star-board geometry in cube coordinates.
//!
//! A hole is a cube coordinate `(x, y, z)` with `x + y + z == 0`
//! lying in either of the two big triangles of the star
//! (`x, y, z <= 4` or `x, y, z >= -4`). That gives the classic
//! 121-hole star: a central hexagon plus six 10-hole points.
//! Each point (`Corner`) is the set of holes with one coordinate
//! at least 5 in absolute value, e.g. `ZPlus` is `z >= 5`.

/// A hole on the star board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cube {
    pub x: i8,
    pub y: i8,
    pub z: i8,
}

impl Cube {
    pub const fn new(x: i8, y: i8, z: i8) -> Cube {
        debug_assert!(x + y + z == 0);
        Cube { x, y, z }
    }

    pub fn is_valid(&self) -> bool {
        (self.x <= 4 && self.y <= 4 && self.z <= 4)
            || (self.x >= -4 && self.y >= -4 && self.z >= -4)
    }

    /// The six neighbour directions on the triangular lattice.
    pub const DIRECTIONS: [Cube; 6] = [
        Cube { x: 1, y: -1, z: 0 },
        Cube { x: 1, y: 0, z: -1 },
        Cube { x: 0, y: 1, z: -1 },
        Cube { x: -1, y: 1, z: 0 },
        Cube { x: -1, y: 0, z: 1 },
        Cube { x: 0, y: -1, z: 1 },
    ];

    pub fn neighbor(&self, dir: Cube) -> Cube {
        Cube {
            x: self.x + dir.x,
            y: self.y + dir.y,
            z: self.z + dir.z,
        }
    }

    /// Lattice (hex) distance: steps through neighbouring holes.
    pub fn distance(&self, other: Cube) -> u32 {
        let dx = (self.x - other.x).unsigned_abs() as u32;
        let dy = (self.y - other.y).unsigned_abs() as u32;
        let dz = (self.z - other.z).unsigned_abs() as u32;
        (dx + dy + dz) / 2
    }

    /// 2D layout position (unit spacing) for rendering: basis
    /// vectors `x -> (1, 0.5)`, `y -> (-1, 0.5)`, `z -> (0, -1)`
    /// (which sum to zero, as cube coordinates must). The `ZMinus`
    /// corner ends up at the bottom, `ZPlus` at the top.
    pub fn to_screen(&self) -> (f32, f32) {
        (
            self.x as f32 - self.y as f32,
            0.5 * (self.x as f32 + self.y as f32) - self.z as f32,
        )
    }
}

/// One of the six 10-hole points of the star.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Corner {
    XPlus,
    YPlus,
    ZPlus,
    XMinus,
    YMinus,
    ZMinus,
}

impl Corner {
    pub const ALL: [Corner; 6] = [
        Corner::ZPlus,
        Corner::XPlus,
        Corner::YMinus,
        Corner::ZMinus,
        Corner::XMinus,
        Corner::YPlus,
    ];

    pub fn opposite(&self) -> Corner {
        match self {
            Corner::XPlus => Corner::XMinus,
            Corner::XMinus => Corner::XPlus,
            Corner::YPlus => Corner::YMinus,
            Corner::YMinus => Corner::YPlus,
            Corner::ZPlus => Corner::ZMinus,
            Corner::ZMinus => Corner::ZPlus,
        }
    }

    /// Whether `cube` is one of this corner's 10 holes.
    pub fn contains(&self, cube: Cube) -> bool {
        if !cube.is_valid() {
            return false;
        }
        match self {
            Corner::XPlus => cube.x >= 5,
            Corner::XMinus => cube.x <= -5,
            Corner::YPlus => cube.y >= 5,
            Corner::YMinus => cube.y <= -5,
            Corner::ZPlus => cube.z >= 5,
            Corner::ZMinus => cube.z <= -5,
        }
    }

    /// All 10 holes of this corner, sorted.
    pub fn cells(&self) -> Vec<Cube> {
        all_holes()
            .into_iter()
            .filter(|&c| self.contains(c))
            .collect()
    }

    pub fn name(&self) -> &'static str {
        match self {
            Corner::XPlus => "lower-right point",
            Corner::YPlus => "lower-left point",
            Corner::ZPlus => "top point",
            Corner::XMinus => "upper-left point",
            Corner::YMinus => "upper-right point",
            Corner::ZMinus => "bottom point",
        }
    }
}

/// Every hole on the star board (121), in a stable sorted order.
pub fn all_holes() -> Vec<Cube> {
    let mut holes = Vec::with_capacity(121);
    for x in -8..=8i8 {
        for y in -8..=8i8 {
            let cube = Cube::new(x, y, (-(x as i16 + y as i16)) as i8);
            if cube.is_valid() {
                holes.push(cube);
            }
        }
    }
    holes.sort();
    holes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_has_121_holes() {
        assert_eq!(all_holes().len(), 121);
    }

    #[test]
    fn each_corner_has_ten_disjoint_holes() {
        let mut seen = std::collections::HashSet::new();
        for corner in Corner::ALL {
            let cells = corner.cells();
            assert_eq!(cells.len(), 10, "{corner:?}");
            for cell in cells {
                assert!(seen.insert(cell), "corners overlap at {cell:?}");
            }
        }
        assert_eq!(seen.len(), 60);
    }

    #[test]
    fn opposite_corners_are_disjoint_and_opposite() {
        for corner in Corner::ALL {
            assert_eq!(corner.opposite().opposite(), corner);
            assert_ne!(corner, corner.opposite());
        }
    }

    #[test]
    fn distance_counts_lattice_steps() {
        let a = Cube::new(0, 0, 0);
        assert_eq!(a.distance(a), 0);
        assert_eq!(a.distance(Cube::new(1, -1, 0)), 1);
        assert_eq!(a.distance(Cube::new(4, 4, -8)), 8);
        assert_eq!(Cube::new(4, 4, -8).distance(Cube::new(-4, -4, 8)), 16);
    }

    #[test]
    fn neighbours_of_center_are_all_valid() {
        let center = Cube::new(0, 0, 0);
        for dir in Cube::DIRECTIONS {
            assert!(center.neighbor(dir).is_valid());
        }
    }
}
