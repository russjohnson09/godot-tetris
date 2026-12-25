//! Moving-hand animation used while a move is being sowed.
//!
//! [`HandAnimation`] glides the hand in a straight line from one
//! pit/store centre to the next over a fixed duration (the sow
//! interval), easing in and out with a smoothstep so it accelerates
//! away from the pit it just dropped in and settles onto the pit it
//! is about to drop in. The app drops each seed only when the leg
//! arrives, so the visible hand, the seed counts, and the drop
//! sound stay in sync. This module is pure geometry/time math —
//! no ggez types — so it can be unit-tested directly.

/// Glide of the sowing hand from one board index to the next.
#[derive(Clone, Copy, Debug)]
pub struct HandAnimation {
    from: (f32, f32),
    to: (f32, f32),
    /// Elapsed fraction of the current leg, in `0.0..=1.0`.
    progress: f32,
    /// Seconds one leg (pit to pit) takes.
    duration: f32,
}

impl HandAnimation {
    /// A hand starting at `from`, gliding to `to` over `duration`
    /// seconds. A non-positive duration falls back to one second so
    /// the animation can never divide by zero or jump instantly.
    pub fn new(from: (f32, f32), to: (f32, f32), duration: f32) -> HandAnimation {
        HandAnimation {
            from,
            to,
            progress: 0.0,
            duration: if duration > 0.0 { duration } else { 1.0 },
        }
    }

    /// Current fingertip position: `from` eased towards `to`.
    pub fn position(&self) -> (f32, f32) {
        lerp(self.from, self.to, smoothstep(self.progress))
    }

    /// Start gliding from the current destination to a new one
    /// (called when the hand arrives and drops a seed).
    pub fn start_leg(&mut self, to: (f32, f32)) {
        self.from = self.to;
        self.to = to;
        self.progress = 0.0;
    }

    /// Advance the glide by `dt` seconds. Returns `true` once the
    /// hand has arrived at its target (and stays put until
    /// [`start_leg`](Self::start_leg) is called).
    pub fn update(&mut self, dt: f32) -> bool {
        if dt > 0.0 {
            self.progress = (self.progress + dt / self.duration).min(1.0);
        }
        self.progress >= 1.0
    }
}

/// Smoothstep easing: slow at both ends of the leg, fastest midway.
fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(from: (f32, f32), to: (f32, f32), t: f32) -> (f32, f32) {
    (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glides_from_start_to_target_and_settles() {
        let mut hand = HandAnimation::new((0.0, 0.0), (100.0, 50.0), 0.5);
        assert_eq!(hand.position(), (0.0, 0.0));
        assert!(!hand.update(0.25));
        // Halfway through the leg the smoothstep is at its midpoint.
        assert_eq!(hand.position(), (50.0, 25.0));
        assert!(!hand.update(0.0), "zero dt does not arrive early");
        assert!(hand.update(0.25));
        assert_eq!(hand.position(), (100.0, 50.0));
        assert!(hand.update(10.0), "stays arrived until the next leg");
        assert_eq!(hand.position(), (100.0, 50.0));
    }

    #[test]
    fn next_leg_starts_from_the_previous_target() {
        let mut hand = HandAnimation::new((0.0, 0.0), (10.0, 0.0), 1.0);
        assert!(hand.update(1.0));
        hand.start_leg((10.0, 20.0));
        assert_eq!(hand.position(), (10.0, 0.0));
        assert!(hand.update(1.0));
        assert_eq!(hand.position(), (10.0, 20.0));
    }

    #[test]
    fn dwelling_leg_stays_in_place() {
        // Used after the last seed drops: the hand rests over the
        // final pit for one interval before the move resolves.
        let mut hand = HandAnimation::new((5.0, 5.0), (5.0, 5.0), 0.5);
        assert!(!hand.update(0.25));
        assert_eq!(hand.position(), (5.0, 5.0));
        assert!(hand.update(0.25));
        assert_eq!(hand.position(), (5.0, 5.0));
    }

    #[test]
    fn non_positive_duration_falls_back() {
        let mut hand = HandAnimation::new((0.0, 0.0), (2.0, 0.0), 0.0);
        assert!(hand.update(1.0));
        assert_eq!(hand.position(), (2.0, 0.0));
    }
}
