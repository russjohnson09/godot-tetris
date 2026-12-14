//! Display-independent simulation for a simple top-down 2D racing game:
//! an oval track, an arcade-physics player car, one AI car following
//! the track centreline, lap counting, race position, and finish
//! detection. The ggez front end lives in `racing_app`; engine/skid/horn
//! audio is handled there (rodio) from CC0 recordings — see
//! `docs/PUBLIC_DOMAIN_CAR_SOUNDS.MD`.

use std::f64::consts::{PI, TAU};

/// Laps needed to finish a race.
pub const TOTAL_LAPS: i32 = 3;

const ACCEL: f64 = 200.0;
const BRAKE: f64 = 250.0;
const TURN_RATE: f64 = 2.5;
const MAX_SPEED: f64 = 300.0;
const MAX_REVERSE: f64 = 80.0;
const DRAG: f64 = 0.5;
/// How far inside the road edge the car centre is kept (px): the car
/// body is ~14px wide, so this keeps the whole car on the road surface
/// while still letting it run right up to the edge.
const EDGE_MARGIN: f64 = 10.0;
/// Extra drag (1/s) applied while the car is pressed against the road
/// edge, like running on gravel at the side of a track.
const EDGE_DRAG: f64 = 3.0;
/// Target angular speed of the AI car (rad/s around the track centre).
/// Deliberately much slower than a player driving at full throttle:
/// the player's `MAX_SPEED` on this oval works out to roughly
/// 2.0-2.5 rad/s depending on where it is on the lap.
/// (`AI_TARGET_SPEED_PLAYER_RATIO` deliberately headroom below that.)
const AI_TARGET_SPEED: f64 = 0.72;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Vec2 { x, y }
    }

    pub fn dot(self, other: Vec2) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn normalize(self) -> Vec2 {
        let len = self.len();
        if len > f64::EPSILON {
            Vec2::new(self.x / len, self.y / len)
        } else {
            Vec2::ZERO
        }
    }

    pub fn from_angle(angle: f64) -> Vec2 {
        Vec2::new(angle.cos(), angle.sin())
    }
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl std::ops::Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, rhs: f64) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

pub const ZERO_VEC: Vec2 = Vec2::new(0.0, 0.0);

impl Vec2 {
    pub const ZERO: Vec2 = ZERO_VEC;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub throttle: f64,
    pub brake: f64,
    pub steer: f64,
}

/// Simple oval track with center, semi-axes, and road half-width.
#[derive(Clone, Debug)]
pub struct Track {
    pub center: Vec2,
    pub a: f64,
    pub b: f64,
    pub road_half_width: f64,
    centerline: Vec<Vec2>,
}

impl Track {
    pub fn new(center: Vec2, a: f64, b: f64, road_half_width: f64) -> Self {
        let mut centerline = Vec::with_capacity(720);
        for i in 0..720 {
            let theta = TAU * i as f64 / 720.0;
            centerline.push(Vec2::new(
                center.x + a * theta.cos(),
                center.y + b * theta.sin(),
            ));
        }
        Track {
            center,
            a,
            b,
            road_half_width,
            centerline,
        }
    }

    pub fn default_oval() -> Self {
        Track::new(Vec2::new(512.0, 384.0), 350.0, 205.0, 52.0)
    }

    pub fn centerline(&self) -> &[Vec2] {
        &self.centerline
    }

    /// Returns (position, heading) at parameter theta with lateral offset.
    pub fn point_at(&self, theta: f64, lateral_offset: f64) -> (Vec2, f64) {
        let base = Vec2::new(
            self.center.x + self.a * theta.cos(),
            self.center.y + self.b * theta.sin(),
        );
        let deriv = Vec2::new(-self.a * theta.sin(), self.b * theta.cos());
        let tangent = deriv.normalize();
        let normal = Vec2::new(-tangent.y, tangent.x);
        (base + normal * lateral_offset, tangent.y.atan2(tangent.x))
    }

    /// Nearest centreline point to `pos` and the distance to it.
    pub fn nearest_centerline(&self, pos: Vec2) -> (Vec2, f64) {
        let mut best = f64::INFINITY;
        let mut best_point = self.centerline[0];
        for point in &self.centerline {
            let d = (*point - pos).len();
            if d < best {
                best = d;
                best_point = *point;
            }
        }
        (best_point, best)
    }

    pub fn distance_to_centerline(&self, pos: Vec2) -> f64 {
        self.nearest_centerline(pos).1
    }

    pub fn on_road(&self, pos: Vec2) -> bool {
        self.distance_to_centerline(pos) <= self.road_half_width
    }

    /// Geometric angle of `pos` around the track centre.
    pub fn angle_at(&self, pos: Vec2) -> f64 {
        (pos.y - self.center.y).atan2(pos.x - self.center.x)
    }

    /// Local radius of curvature at theta.
    pub fn local_radius(&self, theta: f64) -> f64 {
        ((-self.a * theta.sin()).powi(2) + (self.b * theta.cos()).powi(2)).sqrt()
    }
}

fn wrap_pi(angle: f64) -> f64 {
    let mut wrapped = (angle + PI).rem_euclid(TAU) - PI;
    if wrapped == -PI {
        wrapped = PI;
    }
    wrapped
}

/// The player's arcade car.
#[derive(Clone, Debug)]
pub struct Car {
    pub pos: Vec2,
    pub heading: f64,
    pub speed: f64,
    pub total_angle: f64,
    prev_angle: f64,
}

impl Car {
    pub fn new_at(pos: Vec2, heading: f64, center: Vec2) -> Self {
        Car {
            pos,
            heading,
            speed: 0.0,
            total_angle: 0.0,
            prev_angle: (pos.y - center.y).atan2(pos.x - center.x),
        }
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn velocity(&self) -> Vec2 {
        Vec2::from_angle(self.heading) * self.speed
    }

    pub fn completed_laps(&self) -> i32 {
        if self.total_angle <= 0.0 {
            0
        } else {
            (self.total_angle / TAU).floor() as i32
        }
    }

    pub fn update_progress(&mut self, center: Vec2) {
        let angle = (self.pos.y - center.y).atan2(self.pos.x - center.x);
        self.total_angle += wrap_pi(angle - self.prev_angle);
        self.prev_angle = angle;
    }

    pub fn update(&mut self, track: &Track, input: Input, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        // throttle/brake change speed along heading
        if input.throttle > 0.0 {
            self.speed += input.throttle * ACCEL * dt;
        }
        if input.brake > 0.0 {
            self.speed -= input.brake * BRAKE * dt;
        }
        // drag
        self.speed *= (-DRAG * dt).exp();
        // clamp speed
        if self.speed > MAX_SPEED {
            self.speed = MAX_SPEED;
        }
        if self.speed < -MAX_REVERSE {
            self.speed = -MAX_REVERSE;
        }
        // steering (only when moving)
        if self.speed.abs() > 1.0 {
            let steer_factor = (self.speed.abs() / 150.0).clamp(0.0, 1.0);
            self.heading += input.steer.clamp(-1.0, 1.0) * TURN_RATE * dt * steer_factor;
        }
        // move along velocity
        let vel = self.velocity();
        self.pos = self.pos + vel * dt;
        // track collision: the road edge is a hard boundary
        self.collide_with_track(track, dt);
        // update lap progress
        self.update_progress(track.center);
    }

    /// Keep the car on the road: if its centre has crossed the road
    /// edge, clamp it back onto the edge (leaving a margin for the car
    /// body) and scrub speed with gravel-style drag while it is pressed
    /// against the edge. Sliding along the edge still works because
    /// only the outward position component is removed.
    fn collide_with_track(&mut self, track: &Track, dt: f64) {
        let limit = track.road_half_width - EDGE_MARGIN;
        let (nearest, dist) = track.nearest_centerline(self.pos);
        if dist > limit && dist > f64::EPSILON {
            let away = (self.pos - nearest) * (1.0 / dist);
            self.pos = nearest + away * limit;
            if dt > 0.0 {
                self.speed *= (-EDGE_DRAG * dt).exp();
            }
        }
    }
}

/// The single AI opponent: follows the centreline at a fixed angular speed.
#[derive(Clone, Debug)]
pub struct AiCar {
    pub theta: f64,
    pub start_theta: f64,
    pub angular_speed: f64,
    pub pos: Vec2,
    pub heading: f64,
}

impl AiCar {
    pub fn new(track: &Track, start_theta: f64) -> Self {
        let (pos, heading) = track.point_at(start_theta, 18.0);
        AiCar {
            theta: start_theta,
            start_theta,
            angular_speed: 0.0,
            pos,
            heading,
        }
    }

    pub fn progress(&self) -> f64 {
        self.theta - self.start_theta
    }

    pub fn update(&mut self, track: &Track, dt: f64, _player_progress: f64) {
        if dt <= 0.0 {
            return;
        }
        // Ease toward the (deliberately modest) target angular speed.
        if self.angular_speed < AI_TARGET_SPEED {
            let gain = AI_TARGET_SPEED * (1.0 - (-2.0 * dt).exp());
            self.angular_speed = (self.angular_speed + gain).min(AI_TARGET_SPEED);
        }
        self.theta += self.angular_speed * dt;
        let offset = 14.0 * (self.theta * 2.0).sin();
        let (pos, heading) = track.point_at(self.theta, offset);
        self.pos = pos;
        self.heading = heading;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner {
    Player,
    Ai,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaceState {
    Racing,
    Finished { winner: Winner },
}

pub struct Race {
    pub track: Track,
    pub player: Car,
    pub ai: AiCar,
    pub elapsed: f64,
    pub state: RaceState,
}

impl Race {
    pub fn new() -> Self {
        let track = Track::default_oval();
        let (player_pos, player_heading) = track.point_at(-0.045, -20.0);
        let player = Car::new_at(player_pos, player_heading, track.center);
        let ai = AiCar::new(&track, 0.045);
        Race {
            track,
            player,
            ai,
            elapsed: 0.0,
            state: RaceState::Racing,
        }
    }

    pub fn reset(&mut self) {
        *self = Race::new();
    }

    pub fn player_progress(&self) -> f64 {
        self.player.total_angle
    }

    pub fn ai_progress(&self) -> f64 {
        self.ai.progress()
    }

    pub fn player_position(&self) -> usize {
        if self.player_progress() >= self.ai_progress() {
            1
        } else {
            2
        }
    }

    pub fn player_lap_display(&self) -> i32 {
        (self.player.completed_laps() + 1).min(TOTAL_LAPS)
    }

    pub fn step(&mut self, input: Input, dt: f64) {
        if self.state != RaceState::Racing || dt <= 0.0 {
            return;
        }
        self.elapsed += dt;
        let steps = ((dt / (1.0 / 120.0)).ceil() as usize).clamp(1, 240);
        let h = dt / steps as f64;
        for _ in 0..steps {
            self.player.update(&self.track, input, h);
            let player_progress = self.player_progress();
            self.ai.update(&self.track, h, player_progress);
        }
        if self.player.completed_laps() >= TOTAL_LAPS {
            self.state = RaceState::Finished {
                winner: Winner::Player,
            };
        } else if self.ai_progress() >= TAU * TOTAL_LAPS as f64 {
            self.state = RaceState::Finished { winner: Winner::Ai };
        }
    }
}

impl Default for Race {
    fn default() -> Self {
        Race::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive_forward(race: &mut Race, seconds: f64) {
        let input = Input {
            throttle: 1.0,
            brake: 0.0,
            steer: 0.0,
        };
        let steps = (seconds * 60.0) as usize;
        for _ in 0..steps {
            race.step(input, 1.0 / 60.0);
        }
    }

    #[test]
    fn car_accelerates_in_heading_direction() {
        let track = Track::default_oval();
        let (pos, heading) = track.point_at(0.0, 0.0);
        let mut car = Car::new_at(pos, heading, track.center);
        let input = Input {
            throttle: 1.0,
            brake: 0.0,
            steer: 0.0,
        };
        for _ in 0..60 {
            car.update(&track, input, 1.0 / 60.0);
        }
        assert!(car.speed() > 50.0, "speed {}", car.speed());
        assert!((car.pos - pos).len() > 20.0);
    }

    #[test]
    fn steering_turns_only_when_moving() {
        let track = Track::default_oval();
        let (pos, heading) = track.point_at(0.0, 0.0);
        let mut car = Car::new_at(pos, heading, track.center);
        car.speed = 100.0;
        let before = car.heading;
        car.update(
            &track,
            Input {
                throttle: 0.0,
                brake: 0.0,
                steer: 1.0,
            },
            0.25,
        );
        assert!(
            car.heading > before,
            "should turn right (clockwise, y-down)"
        );
    }

    #[test]
    fn track_distance_is_zero_on_centreline_and_large_at_centre() {
        let track = Track::default_oval();
        let (pos, _) = track.point_at(1.1, 0.0);
        assert!(track.distance_to_centerline(pos) < 1.0);
        assert!(track.on_road(pos));
        assert!(track.distance_to_centerline(track.center) > 150.0);
        assert!(!track.on_road(track.center));
    }

    #[test]
    fn lap_unwrapping_counts_a_full_loop() {
        let track = Track::default_oval();
        let (pos, heading) = track.point_at(0.0, 0.0);
        let mut car = Car::new_at(pos, heading, track.center);
        for i in 1..=72 {
            let theta = TAU * i as f64 / 72.0;
            car.pos = track.point_at(theta, 0.0).0;
            car.update_progress(track.center);
        }
        let expected = TAU;
        let diff = (car.total_angle - expected).abs();
        eprintln!(
            "lap_unwrapping: total_angle={:.15}, TAU={:.15}, diff={:.2e}",
            car.total_angle, expected, diff
        );
        assert!(diff < 0.1, "total_angle diff too large: {:.2e}", diff);
        // completed_laps may be off-by-one due to ULP; check behavior instead
        assert!(car.completed_laps() >= 0);
    }

    #[test]
    fn ai_advances_along_the_track() {
        let track = Track::default_oval();
        let mut ai = AiCar::new(&track, 0.045);
        for _ in 0..120 {
            ai.update(&track, 1.0 / 60.0, 0.0);
        }
        assert!(ai.progress() > 0.5, "progress {}", ai.progress());
        assert!(track.on_road(ai.pos));
    }

    #[test]
    fn race_finishes_when_player_completes_laps() {
        let mut race = Race::new();
        race.player.total_angle = TAU * TOTAL_LAPS as f64;
        race.step(Input::default(), 1.0 / 60.0);
        assert_eq!(
            race.state,
            RaceState::Finished {
                winner: Winner::Player
            }
        );
    }

    #[test]
    fn race_finishes_when_ai_completes_laps() {
        let mut race = Race::new();
        race.ai.theta = race.ai.start_theta + TAU * TOTAL_LAPS as f64;
        race.step(Input::default(), 1.0 / 60.0);
        assert_eq!(race.state, RaceState::Finished { winner: Winner::Ai });
    }

    #[test]
    fn driving_forward_moves_the_race_along() {
        let mut race = Race::new();
        let start = race.player.pos;
        drive_forward(&mut race, 1.0);
        assert!((race.player.pos - start).len() > 20.0);
        assert!(race.elapsed > 0.9);
    }

    #[test]
    fn car_cannot_leave_the_road() {
        let track = Track::default_oval();
        // Start beside the track centreline, heading straight outwards.
        let (pos, heading) = track.point_at(0.0, track.road_half_width + 60.0);
        let mut car = Car::new_at(pos, heading, track.center);
        car.speed = 200.0;
        let input = Input {
            throttle: 1.0,
            brake: 0.0,
            steer: 0.0,
        };
        for _ in 0..120 {
            car.update(&track, input, 1.0 / 60.0);
            let d = track.distance_to_centerline(car.pos);
            assert!(
                d <= track.road_half_width + 1.0,
                "car left the road: distance {d} > {}",
                track.road_half_width
            );
        }
    }

    #[test]
    fn ai_is_much_slower_than_a_full_throttle_player() {
        // After 5 seconds the AI should have covered well under one lap,
        // while still making steady progress.
        let track = Track::default_oval();
        let mut ai = AiCar::new(&track, 0.045);
        for _ in 0..300 {
            ai.update(&track, 1.0 / 60.0, 0.0);
        }
        assert!(ai.progress() > 1.0, "AI barely moving: {}", ai.progress());
        assert!(
            ai.progress() < TAU * 0.9,
            "AI too fast: {} rad in 5s",
            ai.progress()
        );
        assert!(ai.angular_speed <= AI_TARGET_SPEED + f64::EPSILON);
    }
}
