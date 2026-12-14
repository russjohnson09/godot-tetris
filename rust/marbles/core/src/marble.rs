//! Marble entity: position, velocity, type, and physics state.

/// Marble diameter in pixels (16x16 cells in the original).
pub const CELL: f32 = 16.0;

/// Marble radius (half of CELL).
pub const RADIUS: f32 = CELL / 2.0;

/// Number of marble types in the original strip (0-8 are colours, 8 is smiley).
pub const NUM_TYPES: usize = 9;

/// Index of the "sensitive" smiley marble.
pub const SMILEY: usize = 8;

/// Index of the "shocked" face (state of smiley after a knock).
pub const SHOCKED: usize = 9;

/// Duration a sensitive marble stays shocked after a knock (seconds).
pub const OH_DURATION: f32 = 0.4;

/// A marble in flight or settled in the pile.
#[derive(Clone, Debug)]
pub struct Marble {
    /// Marble type 0-8 (0-7 colours, 8 = smiley).
    pub marble_type: usize,
    /// Centre position (x, y).
    pub pos: (f32, f32),
    /// Velocity (vx, vy) in pixels per second.
    pub vel: (f32, f32),
    /// Whether this is a sensitive (smiley) marble.
    pub sensitive: bool,
    /// Time remaining in shocked state (seconds).
    pub oh_timer: f32,
    /// Time spent slow/resting (for settle detection).
    pub slow_time: f32,
    /// Age of this marble flight (seconds).
    pub age: f32,
}

impl Marble {
    /// Create a new falling marble at the given position with initial velocity.
    pub fn new(marble_type: usize, pos: (f32, f32), vel: (f32, f32)) -> Marble {
        Marble {
            marble_type,
            pos,
            vel,
            sensitive: marble_type == SMILEY,
            oh_timer: 0.0,
            slow_time: 0.0,
            age: 0.0,
        }
    }

    /// Current display type (shocked face if in oh state).
    pub fn display_type(&self) -> usize {
        if self.sensitive && self.oh_timer > 0.0 {
            SHOCKED
        } else {
            self.marble_type
        }
    }

    /// Speed magnitude.
    pub fn speed(&self) -> f32 {
        (self.vel.0 * self.vel.0 + self.vel.1 * self.vel.1).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_marble_not_sensitive() {
        let m = Marble::new(0, (100.0, 50.0), (0.0, 300.0));
        assert!(!m.sensitive);
        assert_eq!(m.display_type(), 0);
    }

    #[test]
    fn smiley_is_sensitive() {
        let m = Marble::new(SMILEY, (100.0, 50.0), (0.0, 300.0));
        assert!(m.sensitive);
    }

    #[test]
    fn shocked_marble_shows_shocked_face() {
        let mut m = Marble::new(SMILEY, (100.0, 50.0), (0.0, 300.0));
        m.oh_timer = 0.2;
        assert_eq!(m.display_type(), SHOCKED);
    }
}
