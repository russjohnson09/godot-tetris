//! Sound chips used by the Sega Genesis/Mega Drive sound hardware.
//!
//! The console's sound is produced by three cooperating chips: the Yamaha YM2612 FM
//! synthesis chip, the SN76489 Programmable Sound Generator (PSG), and the Z80 CPU that
//! drives both. This module documents each chip's role and provides constants and
//! queries matching the hardware behaviour described in the crate documentation.

/// A sound chip in the Sega Genesis/Mega Drive sound architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// Yamaha YM2612 — FM synthesis chip (6 channels).
    Ym2612,
    /// SN76489 PSG — square-wave/pulse-wave generator plus noise channel.
    SnesPsg,
    /// Zilog Z80 CPU — sound driver that writes registers and mixes samples.
    Z80,
}

impl Chip {
    /// Human-readable name of the chip.
    pub fn name(self) -> &'static str {
        match self {
            Chip::Ym2612 => "Yamaha YM2612",
            Chip::SnesPsg => "SN76489 PSG",
            Chip::Z80 => "Zilog Z80",
        }
    }

    /// FM synthesis channels (0 for chips without FM synthesis).
    pub fn fm_channels(self) -> usize {
        match self {
            Chip::Ym2612 => 6,
            Chip::SnesPsg => 0,
            Chip::Z80 => 0,
        }
    }

    /// Square-wave/pulse tone channels.
    pub fn tone_channels(self) -> usize {
        match self {
            Chip::Ym2612 => 0,
            Chip::SnesPsg => 3,
            Chip::Z80 => 0,
        }
    }

    /// Whether the chip exposes a noise channel.
    pub fn has_noise_channel(self) -> bool {
        matches!(self, Chip::SnesPsg)
    }

    /// Whether the chip writes registers of the other chips (Z80 driver).
    pub fn drives_registers(self) -> bool {
        matches!(self, Chip::Z80)
    }

    /// Output sample rate in Hz when playing game audio.
    pub fn sample_rate_hz(self) -> u32 {
        match self {
            Chip::Ym2612 => 44_100,
            Chip::SnesPsg => 44_100,
            Chip::Z80 => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ym2612_is_fm_synthesis() {
        let chip = Chip::Ym2612;
        assert_eq!(chip.name(), "Yamaha YM2612");
        assert_eq!(chip.fm_channels(), 6);
        assert!(!chip.has_noise_channel());
        assert!(!chip.drives_registers());
    }

    #[test]
    fn psg_has_tones_and_noise() {
        let chip = Chip::SnesPsg;
        assert_eq!(chip.name(), "SN76489 PSG");
        assert_eq!(chip.tone_channels(), 3);
        assert!(chip.has_noise_channel());
        assert_eq!(chip.fm_channels(), 0);
    }

    #[test]
    fn z80_is_the_driver() {
        let chip = Chip::Z80;
        assert_eq!(chip.name(), "Zilog Z80");
        assert!(chip.drives_registers());
        assert_eq!(chip.sample_rate_hz(), 0);
    }
}
