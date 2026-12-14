//! Main game state: ball launcher, physics updates, scoring, win/loss.

use crate::ball::Ball;
use crate::level::{generate_level, Level};
use crate::peg::PegColor;

/// High-level game state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    /// Waiting for player to aim and shoot.
    Aiming,
    /// Ball is in flight.
    BallFlying,
    /// Level completed (all orange pegs cleared).
    LevelWon,
    /// Level lost (out of balls, orange pegs remain).
    LevelLost,
}

/// Gravity acceleration in pixels per second squared.
const GRAVITY: f32 = 800.0;

/// Ball launch speed in pixels per second.
const LAUNCH_SPEED: f32 = 600.0;

/// Peggle game state.
#[derive(Clone, Debug)]
pub struct PeggleGame {
    /// Current level.
    pub level: Level,
    /// The ball (launcher and in-flight ball).
    pub ball: Ball,
    /// Launcher position.
    pub launcher_pos: (f32, f32),
    /// Current aim angle in radians (0 = right, PI/2 = down).
    pub aim_angle: f32,
    /// Balls remaining.
    pub balls_remaining: usize,
    /// Current score.
    pub score: u32,
    /// Current level number (1-indexed for display).
    pub level_number: usize,
    /// Current game state.
    pub state: GameState,
    /// Pegs hit during current ball flight (for visual feedback).
    pub current_flight_hits: Vec<usize>,
}

impl PeggleGame {
    /// Create a new game starting at level 1.
    pub fn new() -> PeggleGame {
        PeggleGame::new_at_level(1)
    }

    /// Create a new game starting at the given level.
    pub fn new_at_level(level_num: usize) -> PeggleGame {
        let level = generate_level(level_num - 1);
        let launcher_pos = (level.config.width / 2.0, 60.0);
        PeggleGame {
            balls_remaining: level.config.balls,
            level_number: level_num,
            level,
            ball: Ball::new(launcher_pos),
            launcher_pos,
            aim_angle: std::f32::consts::FRAC_PI_2, // Aim down
            score: 0,
            state: GameState::Aiming,
            current_flight_hits: Vec::new(),
        }
    }

    /// Set the aim angle (radians, 0 = right, PI/2 = down, PI = left).
    pub fn set_aim_angle(&mut self, angle: f32) {
        // Clamp to reasonable range (mostly downward)
        self.aim_angle = angle.clamp(0.2, std::f32::consts::PI - 0.2);
    }

    /// Fire the ball if in aiming state and balls remain.
    pub fn shoot(&mut self) -> bool {
        if self.state != GameState::Aiming || self.balls_remaining == 0 {
            return false;
        }

        self.balls_remaining -= 1;
        let vx = LAUNCH_SPEED * self.aim_angle.cos();
        let vy = LAUNCH_SPEED * self.aim_angle.sin();
        self.ball.reset(self.launcher_pos);
        self.ball.launch((vx, vy));
        self.state = GameState::BallFlying;
        self.current_flight_hits.clear();
        true
    }

    /// Update physics for one frame. Returns pegs hit this frame.
    pub fn update(&mut self, dt: f32) -> Vec<usize> {
        let mut hits_this_frame = Vec::new();

        if self.state != GameState::BallFlying {
            return hits_this_frame;
        }

        let bounds = (self.level.config.width, self.level.config.height);
        let ball_out = self.ball.update(dt, GRAVITY, bounds);

        // Check collisions with all active pegs
        let mut pegs_to_hit = Vec::new();
        for peg in &self.level.pegs {
            if peg.is_active() {
                // Clone peg data to avoid borrow issues
                let peg_pos = peg.pos;
                let peg_radius = peg.radius;
                let peg_id = peg.id;

                // Temporary ball clone for collision test
                let mut test_ball = self.ball.clone();
                if test_ball.collide_with_peg(peg_pos, peg_radius) {
                    pegs_to_hit.push(peg_id);
                    // Apply the collision result to the real ball
                    self.ball.pos = test_ball.pos;
                    self.ball.vel = test_ball.vel;
                    // Only one collision per frame for stability
                    break;
                }
            }
        }

        // Process hits
        for peg_id in pegs_to_hit {
            if let Some(peg) = self.level.pegs.iter_mut().find(|p| p.id == peg_id) {
                if peg.is_active() {
                    peg.hit();
                    let points = peg.color.points();
                    self.score += points;

                    // Green peg grants extra ball
                    if peg.color == PegColor::Green {
                        self.balls_remaining += 1;
                    }

                    self.ball.pegs_hit.push(peg_id);
                    self.current_flight_hits.push(peg_id);
                    hits_this_frame.push(peg_id);
                }
            }
        }

        // Check if ball went out of bounds
        if ball_out {
            self.end_ball_flight();
        }

        hits_this_frame
    }

    /// End the current ball flight and check win/loss conditions.
    fn end_ball_flight(&mut self) {
        self.ball.flying = false;

        if self.level.is_cleared() {
            // Level won! Bonus for unused balls
            self.score += (self.balls_remaining as u32) * 100;
            self.state = GameState::LevelWon;
        } else if self.balls_remaining == 0 {
            self.state = GameState::LevelLost;
        } else {
            self.state = GameState::Aiming;
            self.ball.reset(self.launcher_pos);
            self.current_flight_hits.clear();
        }
    }

    /// Advance to the next level (call after winning).
    pub fn next_level(&mut self) {
        let next = self.level_number + 1;
        *self = PeggleGame::new_at_level(next);
    }

    /// Restart the current level.
    pub fn restart_level(&mut self) {
        let current = self.level_number;
        let score = self.score;
        *self = PeggleGame::new_at_level(current);
        self.score = score;
    }

    /// Whether the game is in a terminal state (won or lost level).
    pub fn is_game_over(&self) -> bool {
        matches!(self.state, GameState::LevelWon | GameState::LevelLost)
    }

    /// Orange pegs remaining in the current level.
    pub fn orange_remaining(&self) -> usize {
        self.level.orange_remaining()
    }

    /// Total orange pegs in the current level.
    pub fn total_orange(&self) -> usize {
        self.level.total_orange()
    }
}

impl Default for PeggleGame {
    fn default() -> Self {
        PeggleGame::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_starts_aiming() {
        let game = PeggleGame::new();
        assert_eq!(game.state, GameState::Aiming);
        assert!(game.balls_remaining > 0);
    }

    #[test]
    fn shoot_consumes_ball() {
        let mut game = PeggleGame::new();
        let before = game.balls_remaining;
        assert!(game.shoot());
        assert_eq!(game.balls_remaining, before - 1);
        assert_eq!(game.state, GameState::BallFlying);
    }

    #[test]
    fn cannot_shoot_while_flying() {
        let mut game = PeggleGame::new();
        game.shoot();
        assert!(!game.shoot());
    }

    #[test]
    fn level_has_orange_pegs_to_clear() {
        let game = PeggleGame::new();
        assert!(game.total_orange() > 0);
        assert_eq!(game.orange_remaining(), game.total_orange());
    }
}
