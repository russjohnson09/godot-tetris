//! # Sega Genesis Sound
//!
//! Documentation and potential implementation of Sega Genesis (Mega Drive) sound hardware.
//!
//! This crate documents the sound architecture of the Sega Genesis console, including:
//!
//! - **The Yamaha YM2612 FM synthesis chip** — music and sound effects via frequency
//!   operators and envelope generators.
//! - **The SN76489 PSG (Programmable Sound Generator)** — square-wave tones, pulse waves,
//!   and a noise channel for sound effects and percussion.
//! - **The Z80 CPU driver** — writes register values to the YM2612 and SN76489 and handles
//!   sample playback and mixing.
//! - **VGZ / VGM formats** — binary capture formats used by emulators to store audio and
//!   video data from Genesis games.
//! - **Existing emulators** — Genesis Plus GX, BlastEm, Kega Fusion, Reicast, MegaDuck, etc.
//!
//! The Sega Genesis/Mega Drive produces sound through a hybrid architecture:
//!
//! 1. The Z80 CPU writes to registers in the YM2612 and SN76489 chips.
//! 2. The YM2612 generates FM-synthesized tones (music, sound effects).
//! 3. The SN76489 generates square-wave/pulse tones and white/pink noise (sound effects,
//!    percussion).
//! 4. The Z80 mixes FM + PSG + PCM samples into a single output stream (typically ~44.1 kHz).
//!
//! ## Sound chips
//!
//! ### Yamaha YM2612 (FM Synthesis)
//! 6-channel FM synthesis chip (4 channels for music, 2 for percussion). Operates internally
//! at 7.6 MHz and outputs PCM at ~44.1 kHz. Registers include 16-bit frequency registers,
//! 8-bit envelope registers, a 4-bit waveform select, and a 1-bit key-on flag. Used for music
//! in games such as *Streets of Rage*, *Sonic the Hedgehog*, and *Golden Axe*.
//!
//! ### SN76489 (PSG)
//! 3-channel pulse-wave generator (channels A, B, C) plus a noise channel (D). Channels
//! A–C produce square-wave tones with programmable frequency, duty cycle, and volume;
//! channel D produces white/pink noise. Registers include an 8-bit frequency divider,
//! 4-bit waveform/volume/envelope fields. Used for sound effects, explosions, and simple
//! melodies.
//!
//! ### Z80 CPU driver
//! 8-bit CPU that drives the sound hardware via I/O ports, handling sample playback,
//! mixing, and register access for both the YM2612 and SN76489. Its program counter and
//! stack execute sound-related code.
//!
//! ## VGZ and VGM formats
//!
//! - **VGM** (Video Game Music): binary capture format containing PCM audio samples
//!   (8-bit or 16-bit, stereo or mono) and video frames. Used by Genesis emulators to
//!   play back game audio and video. Sample rates are typically 44,100 Hz or 22,050 Hz,
//!   matching the hardware output.
//! - **VGZ** (Video Game Zone): a variant/extension of VGM, commonly produced by tools
//!   capturing audio and video from Genesis games; may carry extra metadata or
//!   compression.
//!
//! ## Existing emulators
//!
//! Emulators supporting Genesis sound hardware emulation and VGZ/VGM playback include
//! Genesis Plus GX (and Mednafen forks), BlastEm, Kega Fusion, Reicast (Mednafen port
//! for Dreamcast), and MegaDuck. These implement YM2612 / SN76489 register behaviour and
//! sample playback mechanisms.
//!
//! ## Implementation notes
//!
//! This crate documents the hardware and may eventually provide Rust types modeling the
//! YM2612 registers and FM synthesis structures, VGZ/VGM parsers, chip/register
//! constants, and tests validating the sound model against known Genesis audio.

#![cfg_attr(not(feature = "std"), no_std)]

// Public modules mirroring the documented areas.
pub mod chip;
pub mod format;
pub mod sound;

pub use chip::Chip;
pub use format::{format_count, Format, KNOWN_FORMATS};
pub use sound::SoundSystem;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chip_list_contains_yamaha_and_psg() {
        assert!(KNOWN_FORMATS.len() == 2);
        assert_eq!(format_count(), 2);
        assert!(Chip::Ym2612.fm_channels() == 6);
        assert_eq!(Chip::SnesPsg.tone_channels(), 3);
        assert!(Chip::SnesPsg.has_noise_channel());
        assert!(Chip::Z80.drives_registers());
    }

    #[test]
    fn formats_are_known() {
        assert!(Format::Vgm.is_vgm());
        assert!(!Format::Vgz.is_vgm());
        assert!(!Format::Vgm.is_vgz());
        assert!(Format::Vgz.is_vgz());
    }

    #[test]
    fn sound_system_default() {
        let sys = SoundSystem::default();
        assert_eq!(sys.chips().len(), 3);
        assert_eq!(sys.sample_rate_hz(), 44_100);
    }
}
