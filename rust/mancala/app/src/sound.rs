//! Seed-placement sound effect.
//!
//! A short synthesized "pebble dropped into a wooden pit" clack:
//! a burst of decaying resonant partials plus a brief noise click at
//! the attack. It is generated in memory as 16-bit PCM WAV bytes
//! (see [`seed_place_wav`]) and played through ggez's built-in audio
//! (`ggez::audio`, rodio under the hood — already a dependency via
//! ggez's default features), so no audio files or extra crates are
//! needed. Each successive drop is pitch-shifted slightly (see
//! [`pitch_for_drop`]) so a long sow does not sound mechanical.
//!
//! Playback is best-effort: if the sound cannot be built (e.g. the
//! bytes fail to decode) [`SeedSound`] silently becomes a no-op
//! rather than failing the game.

use ggez::Context;
use ggez::audio::{SoundData, SoundSource, Source};
use std::f32::consts::TAU;

/// Sample rate (Hz) of the synthesized effect.
const SAMPLE_RATE: u32 = 44_100;
/// Length of one seed-drop clack in seconds.
const DURATION_SECS: f32 = 0.09;
/// Peak amplitude as a fraction of full-scale i16.
const AMPLITUDE: f32 = 0.8;
/// Pitch ratios cycled through per drop, for a little variation.
const PITCHES: [f32; 6] = [1.0, 1.07, 0.94, 1.12, 0.98, 1.03];

/// A playable seed-drop effect. Holds the (optional) ggez audio
/// source plus a running count of drops played, used to vary pitch.
pub struct SeedSound {
    source: Option<Source>,
    drops: usize,
}

impl SeedSound {
    /// Build the effect from synthesized WAV bytes. Never fails:
    /// on any error the sound is disabled and [`Self::play`] is a
    /// no-op.
    pub fn new(ctx: &Context) -> SeedSound {
        let source = SoundData::from_bytes(&seed_place_wav())
            .ok()
            .and_then(|data| Source::from_data(ctx, data).ok());
        SeedSound { source, drops: 0 }
    }

    /// Play one seed-drop clack (restarting it if still playing),
    /// at the next pitch in the [`PITCHES`] cycle.
    pub fn play(&mut self) {
        if let Some(source) = &mut self.source {
            source.set_pitch(pitch_for_drop(self.drops));
            source.play();
        }
        self.drops = self.drops.wrapping_add(1);
    }
}

/// Pitch ratio for the `drop`-th seed of a game (cycles, wrapping).
fn pitch_for_drop(drop: usize) -> f32 {
    PITCHES[drop % PITCHES.len()]
}

/// Synthesize one seed-drop clack as a complete WAV file
/// (mono, 16-bit PCM, [`SAMPLE_RATE`] Hz).
pub fn seed_place_wav() -> Vec<u8> {
    let num_samples = (SAMPLE_RATE as f32 * DURATION_SECS) as usize;
    let mut wav = Vec::with_capacity(44 + num_samples * 2);
    wav.extend_from_slice(&wav_header(num_samples));
    let mut noise_state = 0x2545_F491u32;
    let mut smoothed = 0.0f32;
    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let sample = seed_sample(t, &mut noise_state, &mut smoothed);
        wav.extend_from_slice(&to_i16(sample).to_le_bytes());
    }
    wav
}

/// One output sample of the clack at time `t` seconds: resonant
/// partials under an exponential decay, plus a short smoothed-noise
/// click at the attack. `noise_state`/`smoothed` carry the noise
/// generator across calls.
fn seed_sample(t: f32, noise_state: &mut u32, smoothed: &mut f32) -> f32 {
    let decay = (-55.0 * t).exp();
    let tone = 0.65 * (TAU * 660.0 * t).sin()
        + 0.25 * (TAU * 1320.0 * t).sin()
        + 0.10 * (TAU * 2310.0 * t).sin();
    let click_envelope = (-320.0 * t).exp();
    *smoothed = 0.6 * *smoothed + 0.4 * next_noise(noise_state);
    let click = 0.45 * *smoothed * click_envelope;
    (tone * decay + click).clamp(-1.0, 1.0)
}

/// Next value in [-1, 1] from a tiny xorshift32 generator (fully
/// deterministic, so the effect is identical on every run).
fn next_noise(state: &mut u32) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
}

/// Clamp `sample` to full scale and convert to i16 PCM.
fn to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * AMPLITUDE * i16::MAX as f32) as i16
}

/// Canonical 44-byte WAV header for `num_samples` mono i16 samples.
fn wav_header(num_samples: usize) -> [u8; 44] {
    let data_size = (num_samples * 2) as u32;
    let mut header = [0u8; 44];
    header[0..4].copy_from_slice(b"RIFF");
    header[4..8].copy_from_slice(&(36 + data_size).to_le_bytes());
    header[8..12].copy_from_slice(b"WAVE");
    header[12..16].copy_from_slice(b"fmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes());
    header[22..24].copy_from_slice(&1u16.to_le_bytes());
    header[24..28].copy_from_slice(&SAMPLE_RATE.to_le_bytes());
    header[28..32].copy_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    header[32..34].copy_from_slice(&2u16.to_le_bytes());
    header[34..36].copy_from_slice(&16u16.to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header[40..44].copy_from_slice(&data_size.to_le_bytes());
    header
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(wav: &[u8]) -> Vec<i16> {
        wav[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b))
            .collect()
    }

    #[test]
    fn wav_header_describes_the_payload() {
        let wav = seed_place_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        let riff_size = u32::from_le_bytes(wav[4..8].try_into().unwrap());
        assert_eq!(riff_size as usize, wav.len() - 8);
        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap());
        assert_eq!(data_size as usize, wav.len() - 44);
        let rate = u32::from_le_bytes(wav[24..28].try_into().unwrap());
        assert_eq!(rate, SAMPLE_RATE);
        assert_eq!(
            samples(&wav).len(),
            (SAMPLE_RATE as f32 * DURATION_SECS) as usize
        );
    }

    #[test]
    fn clack_is_audible_and_decays() {
        let wav = seed_place_wav();
        let data = samples(&wav);
        let peak = data.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 8_000, "peak {peak} too quiet to hear");
        let head = &data[..data.len() / 10];
        let tail = &data[data.len() - data.len() / 10..];
        let mean = |s: &[i16]| s.iter().map(|v| f32::from(v.abs())).sum::<f32>() / s.len() as f32;
        assert!(
            mean(tail) < mean(head) / 4.0,
            "tail should be much quieter than the attack"
        );
    }

    #[test]
    fn synthesis_is_deterministic() {
        assert_eq!(seed_place_wav(), seed_place_wav());
    }

    #[test]
    fn pitch_cycles_and_wraps() {
        for (drop, expected) in PITCHES.iter().enumerate() {
            assert_eq!(pitch_for_drop(drop), *expected);
        }
        assert_eq!(pitch_for_drop(PITCHES.len()), PITCHES[0]);
        assert_eq!(pitch_for_drop(PITCHES.len() + 1), PITCHES[1]);
    }
}
