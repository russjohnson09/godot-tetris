//! Ball physics: position, velocity, gravity, and peg collisions.

/// A ball in flight (or ready to launch).
#[derive(Clone, Debug)]
pub struct Ball {
    /// Current position (x, y).
    pub pos: (f32, f32),
    /// Current velocity (vx, vy) in pixels per second.
    pub vel: (f32, f32),
    /// Radius of the ball.
    pub radius: f32,
    /// Whether the ball is currently flying.
    pub flying: bool,
    /// Pegs hit during this flight (for scoring).
    pub pegs_hit: Vec<usize>,
}

impl Ball {
    /// Create a new ball at the launcher position, ready to fire.
    pub fn new(pos: (f32, f32)) -> Ball {
        Ball {
            pos,
            vel: (0.0, 0.0),
            radius: 8.0,
            flying: false,
            pegs_hit: Vec::new(),
        }
    }

    /// Launch the ball with the given velocity.
    pub fn launch(&mut self, velocity: (f32, f32)) {
        self.vel = velocity;
        self.flying = true;
        self.pegs_hit.clear();
    }

    /// Reset the ball to the launcher, ready to fire again.
    pub fn reset(&mut self, pos: (f32, f32)) {
        self.pos = pos;
        self.vel = (0.0, 0.0);
        self.flying = false;
        self.pegs_hit.clear();
    }

    /// Advance physics by `dt` seconds with gravity.
    /// Returns true if the ball went out of bounds (below the play area).
    pub fn update(&mut self, dt: f32, gravity: f32, bounds: (f32, f32)) -> bool {
        if !self.flying {
            return false;
        }

        // Apply gravity to vertical velocity
        self.vel.1 += gravity * dt;

        // Update position
        self.pos.0 += self.vel.0 * dt;
        self.pos.1 += self.vel.1 * dt;

        // Bounce off left/right walls
        let (width, height) = bounds;
        if self.pos.0 - self.radius < 0.0 {
            self.pos.0 = self.radius;
            self.vel.0 = self.vel.0.abs();
        } else if self.pos.0 + self.radius > width {
            self.pos.0 = width - self.radius;
            self.vel.0 = -self.vel.0.abs();
        }

        // Check if ball fell below the bottom
        if self.pos.1 - self.radius > height {
            self.flying = false;
            return true;
        }

        false
    }

    /// Check collision with a peg at `peg_pos` with `peg_radius`.
    /// If colliding, reflects velocity and returns true.
    pub fn collide_with_peg(&mut self, peg_pos: (f32, f32), peg_radius: f32) -> bool {
        let dx = self.pos.0 - peg_pos.0;
        let dy = self.pos.1 - peg_pos.1;
        let dist_sq = dx * dx + dy * dy;
        let min_dist = self.radius + peg_radius;

        if dist_sq < min_dist * min_dist && dist_sq > 0.001 {
            // Collision! Reflect velocity off the peg surface.
            let dist = dist_sq.sqrt();
            let nx = dx / dist;
            let ny = dy / dist;

            // Push ball out of peg
            let overlap = min_dist - dist;
            self.pos.0 += nx * overlap;
            self.pos.1 += ny * overlap;

            // Reflect velocity: v' = v - 2(v·n)n
            let dot = self.vel.0 * nx + self.vel.1 * ny;
            self.vel.0 -= 2.0 * dot * nx;
            self.vel.1 -= 2.0 * dot * ny;

            // Slight energy loss for realism
            self.vel.0 *= 0.98;
            self.vel.1 *= 0.98;

            return true;
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ball_starts_not_flying() {
        let ball = Ball::new((400.0, 50.0));
        assert!(!ball.flying);
    }

    #[test]
    fn ball_launch_sets_flying() {
        let mut ball = Ball::new((400.0, 50.0));
        ball.launch((100.0, 200.0));
        assert!(ball.flying);
        assert_eq!(ball.vel, (100.0, 200.0));
    }

    #[test]
    fn ball_gravity_affects_velocity() {
        let mut ball = Ball::new((400.0, 50.0));
        ball.launch((0.0, 0.0));
        ball.update(0.1, 500.0, (800.0, 600.0));
        // After 0.1s with gravity 500, vy should be ~50
        assert!(ball.vel.1 > 40.0 && ball.vel.1 < 60.0);
    }

    #[test]
    fn ball_bounces_off_walls() {
        let mut ball = Ball::new((10.0, 100.0));
        ball.launch((-100.0, 0.0));
        ball.update(0.1, 0.0, (800.0, 600.0));
        // Should have bounced and be moving right
        assert!(ball.vel.0 > 0.0);
        assert!(ball.pos.0 >= ball.radius);
    }

    #[test]
    fn ball_collision_reflects_velocity() {
        let mut ball = Ball::new((100.0, 100.0));
        ball.launch((100.0, 0.0)); // Moving right

        // Peg directly to the right of ball, overlapping slightly
        let hit = ball.collide_with_peg((115.0, 100.0), 12.0);
        assert!(hit);
        // Velocity should now point left (reflected)
        assert!(ball.vel.0 < 0.0);
    }

    #[test]
    fn update_without_launch_is_noop() {
        let mut ball = Ball::new((400.0, 50.0));
        assert!(!ball.update(1.0, 500.0, (800.0, 600.0)));
        assert_eq!(ball.pos, (400.0, 50.0));
    }

    #[test]
    fn ball_bounces_off_right_wall() {
        let mut ball = Ball::new((795.0, 100.0));
        ball.launch((100.0, 0.0));
        ball.update(0.1, 0.0, (800.0, 600.0));
        assert!(ball.vel.0 < 0.0);
        assert_eq!(ball.pos.0, 800.0 - ball.radius);
    }

    #[test]
    fn ball_falling_out_bottom_reports_done() {
        let mut ball = Ball::new((400.0, 595.0));
        ball.launch((0.0, 200.0));
        let out = ball.update(0.1, 0.0, (800.0, 600.0));
        assert!(out);
        assert!(!ball.flying);
    }

    #[test]
    fn collide_with_peg_misses_when_out_of_range() {
        let mut ball = Ball::new((0.0, 0.0));
        ball.launch((10.0, 0.0));
        assert!(!ball.collide_with_peg((500.0, 500.0), 12.0));
        assert_eq!(ball.vel, (10.0, 0.0), "velocity untouched on a miss");
    }

    #[test]
    fn collide_with_peg_ignores_exact_overlap() {
        let mut ball = Ball::new((100.0, 100.0));
        ball.launch((10.0, 0.0));
        // dist_sq of zero is below the collision threshold.
        assert!(!ball.collide_with_peg((100.0, 100.0), 12.0));
    }

    #[test]
    fn reset_clears_flight_state() {
        let mut ball = Ball::new((400.0, 50.0));
        ball.launch((100.0, 200.0));
        ball.pegs_hit.push(3);
        ball.reset((10.0, 20.0));
        assert_eq!(ball.pos, (10.0, 20.0));
        assert_eq!(ball.vel, (0.0, 0.0));
        assert!(!ball.flying);
        assert!(ball.pegs_hit.is_empty());
    }
}
