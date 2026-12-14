//! Marbles simulation: physics, pin scattering, lattice settling.

use crate::marble::{Marble, CELL, NUM_TYPES, OH_DURATION, RADIUS};
use crate::pin::{Pin, PinSize};
use std::collections::HashSet;

// Physics constants (from the original module analysis)
const GRAVITY: f32 = 900.0;
const DROP_SPEED: f32 = 300.0;
const THROW: f32 = 450.0;
const PIN_BOUNCE: f32 = 0.85;
const WALL_BOUNCE: f32 = 0.65;
const FLOOR_BOUNCE: f32 = 0.55;
const PILE_BOUNCE: f32 = 0.5;
const ROLL_DRAG: f32 = 60.0;
const STOP_SPEED: f32 = 100.0;
const STOP_TIME: f32 = 0.15;
const NEXT_DELAY: f32 = 0.4;
const GIVE_UP_TIME: f32 = 30.0;
const KNOCK_THRESHOLD: f32 = 120.0;
const STEP: f32 = 1.0 / 240.0;

// Lattice constants
const ROW_HEIGHT: f32 = 14.0;

/// Pin count setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinCount {
    None,
    Few,
    Many,
    Lots,
}

impl PinCount {
    /// Screen area per pin (larger = fewer pins).
    fn density(&self) -> f32 {
        match self {
            PinCount::None => f32::INFINITY,
            PinCount::Few => 32800.0,
            PinCount::Many => 28000.0,
            PinCount::Lots => 16400.0,
        }
    }
}

/// Speed setting (multiplier applied to simulation time).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed {
    Slow,
    Medium,
    Fast,
}

impl Speed {
    fn multiplier(&self) -> f32 {
        match self {
            Speed::Slow => 40.0 / 65.0,
            Speed::Medium => 65.0 / 65.0,
            Speed::Fast => 100.0 / 65.0,
        }
    }
}

/// Simulation configuration.
#[derive(Clone, Debug)]
pub struct SimConfig {
    /// Number of pins setting.
    pub pin_count: PinCount,
    /// Pin size.
    pub pin_size: PinSize,
    /// Simulation speed.
    pub speed: Speed,
    /// Seconds before screen clears and pins re-scatter (None = never).
    pub redraw_interval: Option<f32>,
}

impl Default for SimConfig {
    fn default() -> Self {
        SimConfig {
            pin_count: PinCount::Many,
            pin_size: PinSize::Big,
            speed: Speed::Medium,
            redraw_interval: Some(300.0), // 5 minutes
        }
    }
}

/// Settled marble in the pile.
#[derive(Clone, Debug)]
pub struct SettledMarble {
    /// Display type (may be SHOCKED if it was knocked recently).
    pub marble_type: usize,
    /// Centre position.
    pub pos: (f32, f32),
}

/// Main Marbles simulation state.
pub struct MarblesSim {
    /// Current configuration.
    pub config: SimConfig,
    /// Screen width.
    pub width: f32,
    /// Screen height.
    pub height: f32,
    /// Pins scattered on screen.
    pub pins: Vec<Pin>,
    /// Settled marbles in the pile.
    pub pile: Vec<SettledMarble>,
    /// Lattice slots occupied: (row, col) -> true.
    slots: HashSet<(i32, i32)>,
    /// Currently falling marble.
    pub falling: Option<Marble>,
    /// Delay before next marble release.
    wait_timer: f32,
    /// Leftover simulation time not yet stepped: physics only ever advances
    /// in whole `STEP` increments, and the remainder of a frame's `dt` is
    /// carried over here instead of being run as a partial step.
    step_accumulator: f32,
    /// Elapsed time since last reset.
    clock: f32,
    /// RNG state (simple xorshift for determinism in tests).
    rng_state: u64,
}

impl MarblesSim {
    /// Create a new simulation with the given config and screen size.
    pub fn new(config: SimConfig, width: f32, height: f32) -> MarblesSim {
        let mut sim = MarblesSim {
            config,
            width,
            height,
            pins: Vec::new(),
            pile: Vec::new(),
            slots: HashSet::new(),
            falling: None,
            wait_timer: 0.0,
            step_accumulator: 0.0,
            clock: 0.0,
            rng_state: 0x853c_49e6_748f_ea9b, // Fixed seed for reproducibility
        };
        sim.scatter_pins();
        sim
    }

    /// Create with a specific RNG seed (for testing).
    pub fn with_seed(config: SimConfig, width: f32, height: f32, seed: u64) -> MarblesSim {
        let mut sim = MarblesSim::new(config, width, height);
        sim.rng_state = seed;
        sim.pins.clear();
        sim.scatter_pins();
        sim
    }

    /// Simple xorshift RNG returning [0, 1).
    fn rand(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x >> 11) as f32 / (1u64 << 53) as f32
    }

    fn rand_range(&mut self, min: f32, max: f32) -> f32 {
        min + self.rand() * (max - min)
    }

    /// Scatter pins randomly across the screen (no two closer than pin diameter + gap).
    fn scatter_pins(&mut self) {
        self.pins.clear();
        let density = self.config.pin_count.density();
        if density.is_infinite() {
            return;
        }

        let pin_r = self.config.pin_size.radius();
        let wanted = ((self.width * self.height) / density).round() as usize;
        let min_gap = pin_r * 2.0 + 4.0; // diameter + 4px edge gap

        let top = self.height * 0.14;
        let bottom = self.height * 0.9;

        let mut tries = 0;
        while self.pins.len() < wanted && tries < wanted * 200 {
            tries += 1;
            let x = self.rand_range(pin_r + 10.0, self.width - pin_r - 10.0);
            let y = self.rand_range(top, bottom);

            let clear = self.pins.iter().all(|p| {
                let dx = p.pos.0 - x;
                let dy = p.pos.1 - y;
                (dx * dx + dy * dy).sqrt() >= min_gap
            });

            if clear {
                self.pins.push(Pin::new((x, y), pin_r));
            }
        }
    }

    /// Reset the simulation (clear pile, re-scatter pins).
    pub fn reset(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        self.pile.clear();
        self.slots.clear();
        self.falling = None;
        self.wait_timer = 0.0;
        self.step_accumulator = 0.0;
        self.clock = 0.0;
        self.scatter_pins();
    }

    /// Release a new marble from the top.
    fn release_marble(&mut self) {
        let marble_type = (self.rand() * (NUM_TYPES as f32)) as usize % NUM_TYPES;
        let x = self.rand_range(RADIUS, self.width - RADIUS);
        let vx = self.rand_range(-THROW, THROW);
        self.falling = Some(Marble::new(
            marble_type,
            (x, -RADIUS),
            (vx, DROP_SPEED),
        ));
    }

    /// Advance the simulation by `dt` seconds (real time).
    pub fn update(&mut self, dt: f32) {
        let dt = dt * self.config.speed.multiplier();
        let dt = dt.min(0.1);

        self.clock += dt;
        if let Some(interval) = self.config.redraw_interval {
            if self.clock >= interval {
                let (w, h) = (self.width, self.height);
                self.reset(w, h);
                return;
            }
        }

        if self.falling.is_none() {
            self.wait_timer -= dt;
            if self.wait_timer <= 0.0 {
                self.release_marble();
            }
            return;
        }

        // Substep physics for stability, in fixed STEP increments only.
        //
        // The frame dt is accumulated and whole STEPs are run from it; any
        // remainder (< STEP) is carried over to the next frame. Running the
        // remainder as one smaller partial step (the previous code) caused
        // the reported stall: when a marble is at rest on the floor, its
        // tiny bounce velocity is only overcome by a full step's gravity
        // (900 * STEP ~= 3.75 px/s). A small partial step adds less gravity
        // than that, so the marble lifted off the floor for that substep,
        // `resting` was false, and `slow_time` was reset to zero -- on
        // every frame whose dt was not a whole multiple of STEP, i.e.
        // almost every real frame. A marble that had stopped dead could
        // therefore never accumulate STOP_TIME and sat frozen (speed
        // < 1 px/s) until GIVE_UP_TIME, with no next marble released:
        // "marbles are stopping after just one". At exactly 60 or 30 fps
        // dt is a whole multiple of STEP, which is why it appeared to work
        // there. Fixed steps also make trajectories independent of the
        // display's frame rate and jitter.
        self.step_accumulator += dt;
        while self.step_accumulator >= STEP {
            self.step_accumulator -= STEP;
            let sub = STEP;

            let mut marble = self.falling.take().unwrap();
            let resting = self.move_marble(&mut marble, sub);
            marble.age += sub;

            if marble.oh_timer > 0.0 {
                marble.oh_timer -= sub;
            }

            if resting {
                let v = marble.speed();
                let drag = ROLL_DRAG * sub;
                if v > drag && v > 0.001 {
                    marble.vel.0 -= marble.vel.0 / v * drag;
                    marble.vel.1 -= marble.vel.1 / v * drag;
                }
            }

            if resting && marble.speed() < STOP_SPEED {
                marble.slow_time += sub;
            } else {
                marble.slow_time = 0.0;
            }

            if marble.slow_time >= STOP_TIME || marble.age > GIVE_UP_TIME {
                // Discard leftover accumulated time, as the original
                // code discarded the rest of the frame on settling.
                self.step_accumulator = 0.0;
                self.settle_marble(marble);
                return;
            }

            self.falling = Some(marble);
        }
    }

    /// Move one marble by `dt`, handling collisions. Returns true if resting on something.
    fn move_marble(&self, m: &mut Marble, dt: f32) -> bool {
        let mut resting = false;

        m.vel.1 += GRAVITY * dt;
        m.pos.0 += m.vel.0 * dt;
        m.pos.1 += m.vel.1 * dt;

        // Wall bounces
        if m.pos.0 < RADIUS {
            m.pos.0 = RADIUS;
            m.vel.0 = m.vel.0.abs() * WALL_BOUNCE;
        }
        if m.pos.0 > self.width - RADIUS {
            m.pos.0 = self.width - RADIUS;
            m.vel.0 = -m.vel.0.abs() * WALL_BOUNCE;
        }

        // Floor
        if m.pos.1 > self.height - RADIUS {
            m.pos.1 = self.height - RADIUS;
            if m.vel.1 > 0.0 {
                if m.vel.1 > KNOCK_THRESHOLD && m.sensitive {
                    m.oh_timer = OH_DURATION;
                }
                m.vel.1 = -m.vel.1 * FLOOR_BOUNCE;
            }
            resting = true;
        }

        // Pin collisions
        for pin in &self.pins {
            if self.hit_circle(m, pin.pos.0, pin.pos.1, pin.radius + RADIUS, PIN_BOUNCE) {
                resting = true;
            }
        }

        // Pile collisions (settled marbles act as obstacles)
        for settled in &self.pile {
            if self.hit_circle(m, settled.pos.0, settled.pos.1, CELL, PILE_BOUNCE) {
                resting = true;
            }
        }

        resting
    }

    /// Push marble out of a circle and bounce. Returns true if leaning from above.
    fn hit_circle(&self, m: &mut Marble, cx: f32, cy: f32, reach: f32, bounce: f32) -> bool {
        let dx = m.pos.0 - cx;
        let dy = m.pos.1 - cy;
        let d_sq = dx * dx + dy * dy;

        if d_sq >= reach * reach {
            return false;
        }

        let d = if d_sq > 0.001 {
            d_sq.sqrt()
        } else {
            // Marble centre exactly on obstacle centre — push up
            m.pos.0 = cx;
            m.pos.1 = cy - reach;
            return true;
        };

        let nx = dx / d;
        let ny = dy / d;

        // Push out
        m.pos.0 = cx + nx * reach;
        m.pos.1 = cy + ny * reach;

        // Bounce
        let into = m.vel.0 * nx + m.vel.1 * ny;
        if into < 0.0 {
            m.vel.0 -= (1.0 + bounce) * into * nx;
            m.vel.1 -= (1.0 + bounce) * into * ny;
            if -into > KNOCK_THRESHOLD && m.sensitive {
                m.oh_timer = OH_DURATION;
            }
        }

        // Resting if leaning from above
        ny < -0.2
    }

    /// Lattice slot X position for row `k`, column `i`.
    fn slot_x(&self, k: i32, i: i32) -> f32 {
        CELL * i as f32 + RADIUS + (k % 2) as f32 * RADIUS
    }

    /// Whether slot (k, i) is supported from below.
    fn slot_supported(&self, k: i32, i: i32) -> bool {
        if k == 0 {
            return true;
        }
        let below = if k % 2 != 0 {
            [i, i + 1]
        } else {
            [i - 1, i]
        };
        self.slots.contains(&(k - 1, below[0])) && self.slots.contains(&(k - 1, below[1]))
    }

    /// Settle a stopped marble onto the lattice (or leave in place if on a pin).
    fn settle_marble(&mut self, m: Marble) {
        let display_type = m.display_type();

        // Find nearest valid lattice slot
        let mut best_spot: Option<(i32, i32, f32, f32)> = None;
        let mut best_dist = 25.0f32;

        let k0 = ((self.height - RADIUS - m.pos.1) / ROW_HEIGHT).round() as i32;
        for k in (k0 - 1).max(0)..=(k0 + 1) {
            let i0 = ((m.pos.0 - RADIUS - (k % 2) as f32 * RADIUS) / CELL).round() as i32;
            for i in (i0 - 1)..=(i0 + 1) {
                let x = self.slot_x(k, i);
                let y = self.height - RADIUS - k as f32 * ROW_HEIGHT;

                if x < RADIUS || x > self.width - RADIUS {
                    continue;
                }
                if self.slots.contains(&(k, i)) {
                    continue;
                }
                if !self.slot_supported(k, i) {
                    continue;
                }

                let d = ((x - m.pos.0).powi(2) + (y - m.pos.1).powi(2)).sqrt();
                if d < best_dist {
                    best_dist = d;
                    best_spot = Some((k, i, x, y));
                }
            }
        }

        let settled_pos = if let Some((k, i, x, y)) = best_spot {
            self.slots.insert((k, i));
            (x, y)
        } else {
            // Stopped on a pin away from pile — stays put
            m.pos
        };

        self.pile.push(SettledMarble {
            marble_type: display_type,
            pos: settled_pos,
        });

        self.falling = None;
        self.wait_timer = NEXT_DELAY;

        // If pile reached near the top, reset
        if settled_pos.1 < CELL * 2.0 {
            let (w, h) = (self.width, self.height);
            self.reset(w, h);
        }
    }

    /// Number of marbles in the pile.
    pub fn pile_count(&self) -> usize {
        self.pile.len()
    }

    /// Number of pins.
    pub fn pin_count(&self) -> usize {
        self.pins.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_starts_with_pins() {
        let config = SimConfig::default();
        let sim = MarblesSim::new(config, 1024.0, 768.0);
        assert!(sim.pin_count() > 0);
        assert_eq!(sim.pile_count(), 0);
    }

    #[test]
    fn no_pins_setting() {
        let config = SimConfig {
            pin_count: PinCount::None,
            ..Default::default()
        };
        let sim = MarblesSim::new(config, 800.0, 600.0);
        assert_eq!(sim.pin_count(), 0);
    }

    #[test]
    fn marble_eventually_drops() {
        let config = SimConfig::default();
        let mut sim = MarblesSim::with_seed(config, 800.0, 600.0, 42);
        // Run for a few seconds
        for _ in 0..300 {
            sim.update(1.0 / 60.0);
        }
        // Should have at least released a marble (falling or settled)
        assert!(sim.falling.is_some() || sim.pile_count() > 0);
    }

    /// Regression test for "marbles are stopping after just one".
    ///
    /// A marble at rest on the floor must settle promptly even when the
    /// frame dt is not a whole multiple of the 1/240 physics STEP. With
    /// the old code (STEP chunks plus one partial chunk per frame), a
    /// constant dt of 0.0173s left a marble frozen on the floor forever:
    /// the 0.00063s partial step each frame lifted it off the floor for
    /// one substep and reset `slow_time`, so it only "settled" via the
    /// 30s give-up. At exactly 60fps (a whole multiple of STEP) it settled
    /// in 0.15s, which masked the bug in earlier tests.
    #[test]
    fn marble_at_rest_on_floor_settles_with_non_step_dt() {
        let config = SimConfig {
            pin_count: PinCount::None,
            ..Default::default()
        };
        let mut sim = MarblesSim::with_seed(config, 800.0, 600.0, 42);
        sim.falling = Some(Marble::new(0, (400.0, 600.0 - RADIUS), (0.0, -1.0)));

        let mut t = 0.0f32;
        while sim.pile_count() == 0 && t < 5.0 {
            sim.update(0.0173);
            t += 0.0173;
        }
        assert_eq!(
            sim.pile_count(),
            1,
            "marble at rest on the floor never settled under dt=0.0173s"
        );
        assert!(t < 2.0, "settling took {t:.2}s, expected ~0.15s");
    }

    /// The pile must keep growing (a new marble released after each one
    /// settles) under realistic jittered frame times, not just at a
    /// perfectly steady 60fps.
    #[test]
    fn pile_grows_under_jittered_frame_times() {
        let mut sim = MarblesSim::new(SimConfig::default(), 1024.0, 768.0);
        // Deterministic pseudo-jitter in [0.014, 0.024]s, like real
        // display frame times (cf. ggez delta in the app).
        let mut state = 0x1234_5678u64;
        let mut t = 0.0f32;
        let mut first_settle = None;
        while t < 90.0 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let dt = 0.014 + ((state >> 33) % 1000) as f32 / 1000.0 * 0.010;
            sim.update(dt);
            t += dt;
            if first_settle.is_none() && sim.pile_count() > 0 {
                first_settle = Some(t);
            }
        }
        assert!(
            first_settle.map_or(false, |t| t < 30.0),
            "first marble took too long to settle under jittered dt: {first_settle:?}"
        );
        assert!(
            sim.pile_count() >= 8,
            "pile should keep growing under jittered dt, got {} in {t:.0}s",
            sim.pile_count()
        );
    }

    #[test]
    fn pins_dont_overlap() {
        let config = SimConfig::default();
        let sim = MarblesSim::new(config, 1024.0, 768.0);
        let pin_r = sim.config.pin_size.radius();
        let min_gap = pin_r * 2.0 + 4.0;
        for i in 0..sim.pins.len() {
            for j in (i + 1)..sim.pins.len() {
                let dx = sim.pins[i].pos.0 - sim.pins[j].pos.0;
                let dy = sim.pins[i].pos.1 - sim.pins[j].pos.1;
                let d = (dx * dx + dy * dy).sqrt();
                assert!(d >= min_gap - 0.01, "Pins {} and {} too close: {}", i, j, d);
            }
        }
    }
}
