//! Portamento ("glide") between pitches.
//!
//! The original stylophone's continuous metal strip makes pitch glide
//! theremin-style between notes; the plan calls for a short 10–30 ms
//! glide when the stylus moves between pads. [`Glide`] smooths the
//! sounding frequency toward its target with the same one-pole
//! coefficient the lowpass filter uses, so motion is monotonic (no
//! overshoot) and fast to compute without any transcendental functions.

use crate::lowpass::one_pole_coefficient;

/// A pitch that eases toward a target frequency over time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    current_hz: f32,
    target_hz: f32,
    seconds: f32,
}

impl Glide {
    /// Creates a glide with the given time constant in seconds
    /// (`0.02` = 20 ms, the middle of the plan's 10–30 ms range;
    /// `0.0` means change pitch instantly). The current pitch starts
    /// at `0.0` Hz until [`Glide::snap_to`] or a settled target is set.
    pub fn new(seconds: f32) -> Self {
        Glide {
            current_hz: 0.0,
            target_hz: 0.0,
            seconds: sanitize_seconds(seconds),
        }
    }

    /// The pitch currently sounding (before vibrato is applied).
    pub const fn current_hz(&self) -> f32 {
        self.current_hz
    }

    /// The pitch being approached.
    pub const fn target_hz(&self) -> f32 {
        self.target_hz
    }

    /// Whether the current pitch has essentially reached the target
    /// (within `0.1` Hz).
    pub fn is_settled(&self) -> bool {
        (self.current_hz - self.target_hz).abs() < 0.1
    }

    /// Jumps to `hz` immediately and makes it the target (used when a
    /// note starts from silence, so there is no glide up from `0` Hz).
    pub fn snap_to(&mut self, hz: f32) {
        self.current_hz = sanitize_hz(hz);
        self.target_hz = self.current_hz;
    }

    /// Sets the pitch to glide toward; motion happens in [`Glide::tick`].
    pub fn set_target_hz(&mut self, hz: f32) {
        self.target_hz = sanitize_hz(hz);
    }

    /// Advances the glide by one sample at `sample_rate_hz` and returns
    /// the new current pitch.
    pub fn tick(&mut self, sample_rate_hz: f32) -> f32 {
        let coefficient = one_pole_coefficient(self.seconds, sample_rate_hz);
        self.current_hz += coefficient * (self.target_hz - self.current_hz);
        self.current_hz
    }
}

fn sanitize_hz(hz: f32) -> f32 {
    if hz.is_finite() && hz > 0.0 {
        hz
    } else {
        0.0
    }
}

fn sanitize_seconds(seconds: f32) -> f32 {
    if seconds.is_finite() && seconds > 0.0 {
        seconds
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_to_sets_current_and_target_immediately() {
        let mut glide = Glide::new(0.02);
        glide.snap_to(440.0);
        assert_eq!(glide.current_hz(), 440.0);
        assert!(glide.is_settled());
    }

    #[test]
    fn tick_moves_monotonically_toward_the_target_without_overshoot() {
        let mut glide = Glide::new(0.02);
        glide.snap_to(440.0);
        glide.set_target_hz(880.0);
        let mut previous = glide.current_hz();
        for _ in 0..44_100 {
            let current = glide.tick(44_100.0);
            assert!(current >= previous && current <= 880.0, "{current}");
            previous = current;
        }
        assert!(glide.is_settled(), "pitch was {}", glide.current_hz());
    }

    #[test]
    fn zero_glide_time_jumps_straight_to_the_target() {
        let mut glide = Glide::new(0.0);
        glide.snap_to(220.0);
        glide.set_target_hz(330.0);
        assert_eq!(glide.tick(44_100.0), 330.0);
    }

    #[test]
    fn downward_glide_also_converges() {
        let mut glide = Glide::new(0.02);
        glide.snap_to(880.0);
        glide.set_target_hz(220.0);
        for _ in 0..44_100 {
            glide.tick(44_100.0);
        }
        assert!(glide.is_settled());
    }

    #[test]
    fn invalid_frequencies_are_sanitized_to_zero() {
        let mut glide = Glide::new(0.02);
        glide.snap_to(f32::NAN);
        assert_eq!(glide.current_hz(), 0.0);
        glide.set_target_hz(-440.0);
        assert_eq!(glide.target_hz(), 0.0);
    }
}
