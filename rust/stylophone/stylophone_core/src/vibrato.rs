//! Switchable vibrato (pitch LFO).
//!
//! The original stylophone is famous for a strong, fast vibrato that most
//! players leave on permanently. Here the LFO offset is expressed in
//! *cents* (hundredths of a semitone; `12` cents is a semitone), so the
//! caller multiplies the sounding frequency by `2^(cents/1200)` — see
//! [`crate::Voice::next_sample`]. The LFO waveform is a triangle wave:
//! cheap to compute in `no_std` (no `sin()` needed) and close enough to
//! the ear for a ±tens-of-cents wobble.

/// A triangle-wave vibrato LFO with switchable depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vibrato {
    rate_hz: f32,
    depth_cents: f32,
    enabled: bool,
    phase: f32,
}

impl Vibrato {
    /// Creates a vibrato at `rate_hz` with the given depth in cents,
    /// switched on. A depth of `0.0` (and non-finite or negative depths,
    /// which are sanitized to `0.0`) means no audible wobble.
    pub fn new(rate_hz: f32, depth_cents: f32) -> Self {
        Vibrato {
            rate_hz: sanitize_non_negative(rate_hz),
            depth_cents: sanitize_non_negative(depth_cents),
            enabled: true,
            phase: 0.0,
        }
    }

    /// Creates a vibrato with the given rate whose depth is `0.0` —
    /// useful as the "vibrato off" starting point for a front end.
    pub fn off(rate_hz: f32) -> Self {
        Vibrato {
            rate_hz: sanitize_non_negative(rate_hz),
            depth_cents: 0.0,
            enabled: true,
            phase: 0.0,
        }
    }

    /// Whether the LFO is currently contributing an offset.
    pub const fn is_enabled(&self) -> bool {
        self.enabled && self.depth_cents > 0.0
    }

    /// Switches the LFO on or off; its phase is preserved so the pitch
    /// does not jump when it is re-enabled mid-note.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Sets the depth in cents; negative or non-finite values become `0.0`.
    pub fn set_depth_cents(&mut self, depth_cents: f32) {
        self.depth_cents = sanitize_non_negative(depth_cents);
    }

    /// Current pitch offset in cents, in `[-depth, +depth]`. Returns
    /// `0.0` while disabled.
    pub fn offset_cents(&self) -> f32 {
        if !self.is_enabled() {
            return 0.0;
        }
        triangle(self.phase) * self.depth_cents
    }

    /// Advances the LFO phase by one sample at `sample_rate_hz`.
    pub fn advance(&mut self, sample_rate_hz: f32) {
        if sample_rate_hz > 0.0 && sample_rate_hz.is_finite() && self.rate_hz > 0.0 {
            self.phase = (self.phase + self.rate_hz / sample_rate_hz).rem_euclid(1.0);
        }
    }
}

/// Triangle wave in `[-1.0, 1.0]` for a phase in turns (`0.0` at the
/// start of a cycle): `-1` at `0.0`, `+1` at `0.5`, back to `-1` at `1.0`.
fn triangle(phase: f32) -> f32 {
    let p = phase.rem_euclid(1.0);
    if p < 0.5 {
        -1.0 + 4.0 * p
    } else {
        3.0 - 4.0 * p
    }
}

fn sanitize_non_negative(value: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_wave_reaches_its_peaks() {
        assert_eq!(triangle(0.0), -1.0);
        assert_eq!(triangle(0.25), 0.0);
        assert_eq!(triangle(0.5), 1.0);
        assert_eq!(triangle(0.75), 0.0);
        assert_eq!(triangle(1.0), -1.0);
    }

    #[test]
    fn offset_is_bounded_by_the_depth() {
        let mut vibrato = Vibrato::new(6.0, 35.0);
        for _ in 0..44_100 {
            let offset = vibrato.offset_cents();
            assert!(offset.abs() <= 35.0, "offset was {offset}");
            vibrato.advance(44_100.0);
        }
    }

    #[test]
    fn disabled_or_zero_depth_vibrato_has_no_offset() {
        let mut vibrato = Vibrato::new(6.0, 50.0);
        vibrato.set_enabled(false);
        assert_eq!(vibrato.offset_cents(), 0.0);
        vibrato.set_enabled(true);
        vibrato.set_depth_cents(-10.0);
        assert_eq!(vibrato.offset_cents(), 0.0);
        assert_eq!(Vibrato::off(6.0).offset_cents(), 0.0);
    }

    #[test]
    fn one_cycle_at_6_hz_returns_to_the_starting_offset() {
        let mut vibrato = Vibrato::new(6.0, 35.0);
        let start = vibrato.offset_cents();
        for _ in 0..7_350 {
            vibrato.advance(44_100.0);
        }
        assert!((vibrato.offset_cents() - start).abs() < 0.01);
    }
}
