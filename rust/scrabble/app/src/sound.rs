//! Piece-placement sound effects.
//!
//! Two short synthesized knocks generated in memory as 16-bit PCM
//! WAV bytes and played through ggez's built-in audio (`ggez::audio`,
//! rodio under the hood — already a dependency via ggez's default
//! features), so no audio files or extra crates are needed: a light
//! knock for a quiet step and a lower, louder knock for a capture.
//! Playback is best-effort: on any error a sound silently becomes a
//! no-op rather than failing the game.

use ggez::Context;
use ggez::audio::{SoundData, SoundSource, Source};
use std::f32::consts::TAU;

/// Sample rate (Hz) of the synthesized effects.
const SAMPLE_RATE: u32 = 44_100;

/// A playable knock effect built from synthesized WAV bytes.
pub struct KnockSound {
    source: Option<Source>,
}

impl KnockSound {
    /// Build from `bytes` (a complete WAV file). Never fails: on any
    /// error the sound is disabled and [`play`](Self::play) is a no-op.
    pub fn from_wav(ctx: &Context, bytes: &[u8]) -> KnockSound {
        let source = SoundData::from_bytes(bytes)
            .ok()
            .and_then(|data| Source::from_data(ctx, data).ok());
        KnockSound { source }
    }

    /// Play the knock (restarting it if still playing).
    pub fn play(&self) {
        if let Some(source) = &self.source {
            source.play();
        }
    }
}

/// The two placement sounds: quiet step and capture.
pub struct BoardSounds {
    step: KnockSound,
    capture: KnockSound,
}

impl BoardSounds {
    pub fn new(ctx: &Context) -> BoardSounds {
        BoardSounds {
            step: KnockSound::from_wav(ctx, &knock_wav(720.0, 0.09, 0.55)),
            capture: KnockSound::from_wav(ctx, &knock_wav(240.0, 0.16, 0.9)),
        }
    }

    /// Quiet-step knock.
    pub fn play_step(&self) {
        self.step.play();
    }

    /// Capture knock.
    pub fn play_capture(&self) {
        self.capture.play();
    }
}

/// Synthesize one decaying knock as a complete WAV file (mono,
/// 16-bit PCM): a resonant partial stack under an exponential decay
/// plus a short smoothed-noise click at the attack.
pub fn knock_wav(base_hz: f32, duration: f32, amplitude: f32) -> Vec<u8> {
    let num_samples = (SAMPLE_RATE as f32 * duration) as usize;
    let mut wav = Vec::with_capacity(44 + num_samples * 2);
    wav.extend_from_slice(&wav_header(num_samples));
    let mut noise_state = 0x2545_F491u32;
    let mut smoothed = 0.0f32;
    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let sample = knock_sample(t, base_hz, &mut noise_state, &mut smoothed);
        wav.extend_from_slice(&to_i16(sample, amplitude).to_le_bytes());
    }
    wav
}

/// One output sample at time `t` seconds.
fn knock_sample(t: f32, base_hz: f32, noise_state: &mut u32, smoothed: &mut f32) -> f32 {
    let decay = (-40.0 * t).exp();
    let tone = 0.65 * (TAU * base_hz * t).sin()
        + 0.25 * (TAU * base_hz * 2.0 * t).sin()
        + 0.10 * (TAU * base_hz * 3.3 * t).sin();
    *smoothed = 0.6 * *smoothed + 0.4 * next_noise(noise_state);
    let click = 0.45 * *smoothed * (-300.0 * t).exp();
    (tone * decay + click).clamp(-1.0, 1.0)
}

/// Next value in [-1, 1] from a tiny xorshift32 generator (fully
/// deterministic, so the effects are identical on every run).
fn next_noise(state: &mut u32) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
}

/// Clamp `sample` to full scale and convert to i16 PCM.
fn to_i16(sample: f32, amplitude: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * amplitude * i16::MAX as f32) as i16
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
        let wav = knock_wav(720.0, 0.09, 0.55);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        let riff_size = u32::from_le_bytes(wav[4..8].try_into().unwrap());
        assert_eq!(riff_size as usize, wav.len() - 8);
        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap());
        assert_eq!(data_size as usize, wav.len() - 44);
        let rate = u32::from_le_bytes(wav[24..28].try_into().unwrap());
        assert_eq!(rate, SAMPLE_RATE);
    }

    #[test]
    fn knock_is_audible_and_decays() {
        let wav = knock_wav(240.0, 0.16, 0.9);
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
        assert_eq!(knock_wav(440.0, 0.1, 0.7), knock_wav(440.0, 0.1, 0.7));
    }
}
