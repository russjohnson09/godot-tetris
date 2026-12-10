//! One-pole lowpass filtering.
//!
//! A resistive-capacitor style one-pole filter is all a buzzy square wave
//! needs: it rounds the harshest harmonics off, and (in [`crate::Voice`])
//! its cutoff tracks the sounding pitch. The smoothing coefficient uses
//! the exact RC discretization `alpha = dt / (RC + dt)` with
//! `RC = 1 / (2*pi*cutoff)`, which needs no `exp()` call and therefore
//! stays usable in `no_std` firmware.

use core::f32::consts::TAU;

/// Coefficient in the range `0.0..=1.0` for one-pole smoothing with the
/// given time constant (seconds) at the given sample rate (Hz).
///
/// Returns `1.0` (jump straight to the target) when the time constant is
/// zero, and `0.0` (never move) for a non-positive sample rate.
pub(crate) fn one_pole_coefficient(time_constant_seconds: f32, sample_rate_hz: f32) -> f32 {
    if !sample_rate_hz.is_finite() || sample_rate_hz <= 0.0 {
        return 0.0;
    }
    if time_constant_seconds.is_nan() || time_constant_seconds <= 0.0 {
        return 1.0;
    }
    let dt = 1.0 / sample_rate_hz;
    (dt / (time_constant_seconds + dt)).clamp(0.0, 1.0)
}

/// A one-pole (single energy-storage-element) lowpass filter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LowpassFilter {
    cutoff_hz: f32,
    sample_rate_hz: f32,
    state: f32,
}

impl LowpassFilter {
    /// Creates a filter with the given cutoff and sample rates (Hz).
    /// Invalid values are sanitized: a non-positive cutoff keeps the
    /// initial state forever, a non-positive sample rate never advances.
    pub fn new(cutoff_hz: f32, sample_rate_hz: f32) -> Self {
        LowpassFilter {
            cutoff_hz: sanitize_rate(cutoff_hz),
            sample_rate_hz: sanitize_rate(sample_rate_hz),
            state: 0.0,
        }
    }

    /// Current filter state (the most recent output).
    pub const fn state(&self) -> f32 {
        self.state
    }

    /// The (sanitized) cutoff frequency in Hertz.
    pub const fn cutoff_hz(&self) -> f32 {
        self.cutoff_hz
    }

    /// Sets the cutoff frequency (Hz); non-positive or non-finite values
    /// are treated as `0.0` (output stays at the current state).
    pub fn set_cutoff_hz(&mut self, cutoff_hz: f32) {
        self.cutoff_hz = sanitize_rate(cutoff_hz);
    }

    /// Resets the filter state to `value` (e.g. `0.0` at note start).
    pub fn reset(&mut self, value: f32) {
        self.state = if value.is_finite() { value } else { 0.0 };
    }

    /// Smoothing coefficient for the current cutoff and sample rate.
    fn coefficient(&self) -> f32 {
        if self.cutoff_hz <= 0.0 {
            return 0.0;
        }
        let time_constant = 1.0 / (TAU * self.cutoff_hz);
        one_pole_coefficient(time_constant, self.sample_rate_hz)
    }

    /// Feeds one sample and returns the filtered output:
    /// `state += alpha * (input - state)`.
    pub fn process(&mut self, input: f32) -> f32 {
        let input = if input.is_finite() { input } else { 0.0 };
        self.state += self.coefficient() * (input - self.state);
        self.state
    }
}

fn sanitize_rate(rate_hz: f32) -> f32 {
    if rate_hz.is_finite() && rate_hz > 0.0 {
        rate_hz
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dc_input_settles_to_the_input_value() {
        let mut filter = LowpassFilter::new(1000.0, 44_100.0);
        let mut output = 0.0;
        for _ in 0..10_000 {
            output = filter.process(1.0);
        }
        assert!((output - 1.0).abs() < 0.001, "output was {output}");
    }

    #[test]
    fn step_response_starts_small_for_a_low_cutoff() {
        let mut filter = LowpassFilter::new(100.0, 44_100.0);
        let first = filter.process(1.0);
        assert!(first > 0.0 && first < 0.05, "first sample was {first}");
    }

    #[test]
    fn higher_cutoff_reacts_faster_than_lower_cutoff() {
        let mut low = LowpassFilter::new(100.0, 44_100.0);
        let mut high = LowpassFilter::new(5000.0, 44_100.0);
        for _ in 0..10 {
            low.process(1.0);
            high.process(1.0);
        }
        assert!(high.state() > low.state());
    }

    #[test]
    fn zero_cutoff_holds_state_and_reset_restores_it() {
        let mut filter = LowpassFilter::new(0.0, 44_100.0);
        assert_eq!(filter.process(1.0), 0.0);
        filter.reset(0.5);
        assert_eq!(filter.state(), 0.5);
        filter.set_cutoff_hz(f32::NAN);
        assert_eq!(filter.cutoff_hz(), 0.0);
    }

    #[test]
    fn coefficient_is_one_for_zero_time_constant_and_zero_for_bad_rates() {
        assert_eq!(one_pole_coefficient(0.0, 44_100.0), 1.0);
        assert_eq!(one_pole_coefficient(0.01, 0.0), 0.0);
        let coefficient = one_pole_coefficient(0.01, 44_100.0);
        assert!(coefficient > 0.0 && coefficient < 1.0);
    }
}
