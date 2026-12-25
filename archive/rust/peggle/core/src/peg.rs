//! Peg definitions: colours, positions, and hit state.

/// Unique identifier for a peg within a level.
pub type PegId = usize;

/// Colour/type of a peg, determining its scoring and effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PegColor {
    /// Blue pegs: worth 10 points each.
    Blue,
    /// Orange pegs: must all be cleared to complete the level. Worth 10 points.
    Orange,
    /// Green pegs: bonus pegs that grant an extra ball when hit.
    Green,
    /// Purple pegs: worth 50 points (5× normal value).
    Purple,
}

impl PegColor {
    /// Points awarded when this peg is hit.
    pub fn points(&self) -> u32 {
        match self {
            PegColor::Blue | PegColor::Orange => 10,
            PegColor::Green => 10,
            PegColor::Purple => 50,
        }
    }
}

/// A single peg on the board.
#[derive(Clone, Debug)]
pub struct Peg {
    /// Unique id within the level.
    pub id: PegId,
    /// Centre position (x, y) in game coordinates.
    pub pos: (f32, f32),
    /// Radius of the peg.
    pub radius: f32,
    /// Colour/type of this peg.
    pub color: PegColor,
    /// Whether this peg has been hit and removed.
    pub hit: bool,
}

impl Peg {
    /// Create a new peg at the given position.
    pub fn new(id: PegId, pos: (f32, f32), color: PegColor) -> Peg {
        Peg {
            id,
            pos,
            radius: 12.0,
            color,
            hit: false,
        }
    }

    /// Whether this peg is still in play (not hit).
    pub fn is_active(&self) -> bool {
        !self.hit
    }

    /// Mark this peg as hit.
    pub fn hit(&mut self) {
        self.hit = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peg_starts_unhit() {
        let peg = Peg::new(0, (100.0, 200.0), PegColor::Blue);
        assert!(peg.is_active());
        assert!(!peg.hit);
    }

    #[test]
    fn peg_hit_marks_inactive() {
        let mut peg = Peg::new(0, (100.0, 200.0), PegColor::Orange);
        peg.hit();
        assert!(!peg.is_active());
        assert!(peg.hit);
    }

    #[test]
    fn peg_points() {
        assert_eq!(PegColor::Blue.points(), 10);
        assert_eq!(PegColor::Orange.points(), 10);
        assert_eq!(PegColor::Green.points(), 10);
        assert_eq!(PegColor::Purple.points(), 50);
    }
}
