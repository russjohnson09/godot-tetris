//! The synthesizer voice: square-wave oscillator + glide + vibrato +
//! pitch-tracking lowpass.
//!
//! This is the plan's synthesis chain ("square-wave core … through a
//! one-pole lowpass whose cutoff tracks pitch; vibrato LFO ~6 Hz;
//! short portamento") as a sample-at-a-time state machine. It owns no
//! audio device: the future RP2040 firmware calls
//! [`Voice::next_sample`] (or [`Voice::render`]) from its PIO I2S / PWM
//! output path, and host code can render with it directly — which is
//! what the tests below do.

use crate::glide::Glide;
use crate::lowpass::LowpassFilter;
use crate::vibrato::Vibrato;

/// Tuning for a [`Voice`]. Defaults match the plan: 44.1 kHz samples,
/// a 20 ms glide, a 6 Hz / 35-cent vibrato, and a lowpass cutoff at
/// four times the sounding pitch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoiceConfig {
    /// Samples per second the voice will be advanced at.
    pub sample_rate_hz: f32,
    /// Portamento time constant in seconds (`0.02` = 20 ms).
    pub glide_seconds: f32,
    /// Vibrato LFO; see [`Vibrato`].
    pub vibrato: Vibrato,
    /// Lowpass cutoff as a multiple of the sounding pitch
    /// (e.g. `4.0` keeps a few harmonics of the square wave).
    pub cutoff_multiple: f32,
    /// Peak amplitude in `0.0..=1.0`.
    pub amplitude: f32,
}

impl Default for VoiceConfig {
    fn default() -> Self {
        VoiceConfig {
            sample_rate_hz: 44_100.0,
            glide_seconds: 0.02,
            vibrato: Vibrato::new(6.0, 35.0),
            cutoff_multiple: 4.0,
            amplitude: 0.8,
        }
    }
}

/// A monophonic stylophone voice.
#[derive(Clone, Debug)]
pub struct Voice {
    sample_rate_hz: f32,
    glide: Glide,
    vibrato: Vibrato,
    filter: LowpassFilter,
    cutoff_multiple: f32,
    amplitude: f32,
    phase: f32,
    active: bool,
}

impl Voice {
    /// Creates a silent voice from `config`; call [`Voice::note_on`]
    /// to start a pitch. Invalid config values are sanitized (see the
    /// field docs on [`VoiceConfig`]).
    pub fn new(config: VoiceConfig) -> Self {
        let sample_rate_hz = sanitize_positive(config.sample_rate_hz, 44_100.0);
        Voice {
            sample_rate_hz,
            glide: Glide::new(config.glide_seconds),
            vibrato: config.vibrato,
            filter: LowpassFilter::new(sample_rate_hz * 0.25, sample_rate_hz),
            cutoff_multiple: sanitize_positive(config.cutoff_multiple, 4.0),
            amplitude: sanitize_amplitude(config.amplitude),
            phase: 0.0,
            active: false,
        }
    }

    /// Whether a note is currently sounding.
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Pitch currently sounding, including the vibrato offset (Hz);
    /// `0.0` while silent.
    pub fn frequency_hz(&self) -> f32 {
        if !self.active {
            return 0.0;
        }
        self.glide.current_hz() * cents_to_ratio(self.vibrato.offset_cents())
    }

    /// Starts (or glides to) `frequency_hz`. Starting from silence snaps
    /// straight to the pitch; moving between sounding notes glides.
    /// A non-positive frequency acts as [`Voice::note_off`].
    pub fn note_on(&mut self, frequency_hz: f32) {
        let hz = sanitize_positive(frequency_hz, 0.0);
        if hz <= 0.0 {
            self.note_off();
            return;
        }
        if !self.active {
            self.glide.snap_to(hz);
        } else {
            self.glide.set_target_hz(hz);
        }
        self.active = true;
    }

    /// Ends the note; subsequent samples decay through the lowpass to
    /// silence instead of cutting off instantly.
    pub fn note_off(&mut self) {
        self.active = false;
        self.glide.set_target_hz(0.0);
    }

    /// Produces the next sample in roughly `[-1.0, 1.0]`.
    pub fn next_sample(&mut self) -> f32 {
        if !self.active {
            return self.filter.process(0.0);
        }
        let frequency_hz = self.sounding_frequency();
        self.filter
            .set_cutoff_hz(frequency_hz * self.cutoff_multiple);
        self.vibrato.advance(self.sample_rate_hz);
        let square = self.advance_phase(frequency_hz);
        self.filter.process(square * self.amplitude)
    }

    /// Fills `buffer` with [`Voice::next_sample`]s.
    pub fn render(&mut self, buffer: &mut [f32]) {
        for sample in buffer.iter_mut() {
            *sample = self.next_sample();
        }
    }

    fn sounding_frequency(&mut self) -> f32 {
        let glided = self.glide.tick(self.sample_rate_hz);
        glided * cents_to_ratio(self.vibrato.offset_cents())
    }

    fn advance_phase(&mut self, frequency_hz: f32) -> f32 {
        self.phase = (self.phase + frequency_hz / self.sample_rate_hz).rem_euclid(1.0);
        if self.phase < 0.5 {
            1.0
        } else {
            -1.0
        }
    }
}

fn cents_to_ratio(cents: f32) -> f32 {
    2f32.powf(cents / 1200.0)
}

fn sanitize_positive(value: f32, fallback: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback
    }
}

fn sanitize_amplitude(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent_vibrato_config() -> VoiceConfig {
        VoiceConfig {
            vibrato: Vibrato::off(6.0),
            ..VoiceConfig::default()
        }
    }

    #[test]
    fn fresh_voice_is_silent() {
        let mut voice = Voice::new(VoiceConfig::default());
        assert!(!voice.is_active());
        assert_eq!(voice.frequency_hz(), 0.0);
        assert_eq!(voice.next_sample(), 0.0);
    }

    #[test]
    fn note_on_produces_bounded_non_silent_samples() {
        let mut voice = Voice::new(silent_vibrato_config());
        voice.note_on(440.0);
        let mut buffer = [0.0f32; 4410];
        voice.render(&mut buffer);
        let peak = buffer.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
        assert!(peak > 0.1 && peak <= 0.8, "peak was {peak}");
        assert!(buffer.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }

    #[test]
    fn note_off_decays_to_silence() {
        let mut voice = Voice::new(silent_vibrato_config());
        voice.note_on(440.0);
        voice.render(&mut [0.0f32; 441]);
        voice.note_off();
        let mut buffer = [0.0f32; 4410];
        voice.render(&mut buffer);
        let tail = buffer[buffer.len() - 100..]
            .iter()
            .fold(0.0f32, |peak, s| peak.max(s.abs()));
        assert!(tail < 0.001, "tail peak was {tail}");
    }

    #[test]
    fn steady_note_frequency_tracks_the_target() {
        let mut voice = Voice::new(silent_vibrato_config());
        voice.note_on(440.0);
        voice.render(&mut [0.0f32; 4410]);
        assert!((voice.frequency_hz() - 440.0).abs() < 0.5);
    }

    #[test]
    fn vibrato_moves_the_sounding_frequency() {
        let mut voice = Voice::new(VoiceConfig::default());
        voice.note_on(440.0);
        let mut lowest = f32::INFINITY;
        let mut highest = 0.0f32;
        for _ in 0..44_100 {
            voice.next_sample();
            lowest = lowest.min(voice.frequency_hz());
            highest = highest.max(voice.frequency_hz());
        }
        // 35 cents around 440 Hz is roughly 431..449 Hz.
        assert!(lowest > 420.0 && lowest < 440.0, "lowest was {lowest}");
        assert!(highest > 440.0 && highest < 460.0, "highest was {highest}");
    }

    #[test]
    fn glide_between_notes_is_continuous() {
        let mut voice = Voice::new(silent_vibrato_config());
        voice.note_on(440.0);
        voice.render(&mut [0.0f32; 441]);
        voice.note_on(880.0);
        voice.render(&mut [0.0f32; 441]);
        let midway = voice.frequency_hz();
        assert!(midway > 440.0 && midway < 880.0, "midway was {midway}");
        voice.render(&mut [0.0f32; 44_100]);
        assert!((voice.frequency_hz() - 880.0).abs() < 0.5);
    }

    #[test]
    fn invalid_pitches_and_configs_do_not_produce_nan_samples() {
        let mut voice = Voice::new(VoiceConfig {
            sample_rate_hz: f32::NAN,
            amplitude: f32::INFINITY,
            ..VoiceConfig::default()
        });
        voice.note_on(f32::NAN);
        assert!(!voice.is_active());
        voice.note_on(440.0);
        let mut buffer = [0.0f32; 512];
        voice.render(&mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
