//! Sound production on the Sega Genesis/Mega Drive.
//!
//! This module documents how game audio is synthesized and played back using the YM2612 FM
//! synthesis chip, SN76489 PSG, and Z80 CPU driver. It may eventually provide Rust types for
//! modeling register structures, sample playback, and mixing.

use crate::Chip;

/// A description of a sound system configuration for the Sega Genesis.
#[derive(Debug, Clone)]
pub struct SoundSystem {
    pub chips: Vec<Chip>,
    /// Output sample rate in Hz (when playing game audio).
    pub sample_rate_hz: u32,
}

impl SoundSystem {
    /// Create a new sound system with all three chips driving registers.
    pub fn new() -> Self {
        let chips = vec![
            Chip::Ym2612,
            Chip::SnesPsg,
            Chip::Z80,
        ];
        SoundSystem {
            chips,
            sample_rate_hz: 44_100,
        }
    }

    /// Return the list of chips configured in this system.
    pub fn chips(&self) -> &[Chip] {
        &self.chips
    }

    /// Return the output sample rate.
    pub fn sample_rate_hz(&self) -> u32 {
        self.sample_rate_hz
    }
}

impl Default for SoundSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_system_has_all_chips() {
        let sys = SoundSystem::default();
        assert_eq!(sys.chips().len(), 3);
        assert!(sys.chips().contains(&Chip::Ym2612));
        assert!(sys.chips().contains(&Chip::SnesPsg));
        assert!(sys.chips().contains(&Chip::Z80));
    }

    #[test]
    fn sample_rate_is_44k() {
        let sys = SoundSystem::default();
        assert_eq!(sys.sample_rate_hz(), 44_100);
    }
}
