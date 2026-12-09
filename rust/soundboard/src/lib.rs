//! `soundboard` — a small, sharable sound library.
//!
//! It synthesizes simple melodies in memory as 16-bit PCM WAV data and can
//! play them back through the default audio output device (via the `rodio`
//! crate). It ships with two built-in tunes: "Twinkle Twinkle Little Star"
//! and the opening phrase of "All Star" by Smash Mouth ([`ALL_STAR_OPENING`]).
//!
//! The crate is built as both a shared library (`cdylib`) and a normal Rust
//! library (`rlib`), so it can be linked from other Rust projects in this
//! workspace or loaded by non-Rust tools.
//!
//! # Example
//!
//! ```no_run
//! use soundboard::Soundboard;
//!
//! if let Ok(board) = Soundboard::new() {
//!     let _ = board.play_twinkle_twinkle();
//! }
//! ```
//!
//! Without any audio hardware involved, the tunes can also be obtained as
//! raw WAV bytes via [`twinkle_twinkle_wav`] and [`all_star_opening_wav`].

use rodio::decoder::DecoderError;
use rodio::{Decoder, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink};
use std::fmt;
use std::io::Cursor;

/// Sample rate (Hz) of synthesized audio.
pub const SAMPLE_RATE: u32 = 44_100;

/// Default duration of one beat (a quarter note) in seconds.
pub const DEFAULT_BEAT_SECONDS: f32 = 0.5;

// Note frequencies in equal temperament (A4 = 440 Hz), octave 4.
pub const C4: f32 = 261.63;
pub const D4: f32 = 293.66;
pub const E4: f32 = 329.63;
pub const F4: f32 = 349.23;
pub const G4: f32 = 392.00;
pub const A4: f32 = 440.00;
pub const B4: f32 = 493.88;

/// A single musical note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// Pitch of the note in Hertz.
    pub frequency_hz: f32,
    /// Length of the note in beats (1.0 = one quarter note, 2.0 = one half note).
    pub beats: f32,
}

impl Note {
    /// Creates a note with the given frequency (Hz) and length (in beats).
    pub const fn new(frequency_hz: f32, beats: f32) -> Self {
        Note {
            frequency_hz,
            beats,
        }
    }
}

/// "Twinkle Twinkle Little Star" in C major.
///
/// Each line of the song is 8 beats long; the last note of every line is a
/// half note (2 beats). The full melody is 42 notes / 48 beats.
pub const TWINKLE_TWINKLE: &[Note] = &[
    // Twinkle, twinkle, little star,
    Note::new(C4, 1.0),
    Note::new(C4, 1.0),
    Note::new(G4, 1.0),
    Note::new(G4, 1.0),
    Note::new(A4, 1.0),
    Note::new(A4, 1.0),
    Note::new(G4, 2.0),
    // How I wonder what you are!
    Note::new(F4, 1.0),
    Note::new(F4, 1.0),
    Note::new(E4, 1.0),
    Note::new(E4, 1.0),
    Note::new(D4, 1.0),
    Note::new(D4, 1.0),
    Note::new(C4, 2.0),
    // Up above the world so high,
    Note::new(G4, 1.0),
    Note::new(G4, 1.0),
    Note::new(F4, 1.0),
    Note::new(F4, 1.0),
    Note::new(E4, 1.0),
    Note::new(E4, 1.0),
    Note::new(D4, 2.0),
    // Like a diamond in the sky,
    Note::new(G4, 1.0),
    Note::new(G4, 1.0),
    Note::new(F4, 1.0),
    Note::new(F4, 1.0),
    Note::new(E4, 1.0),
    Note::new(E4, 1.0),
    Note::new(D4, 2.0),
    // Twinkle, twinkle, little star,
    Note::new(C4, 1.0),
    Note::new(C4, 1.0),
    Note::new(G4, 1.0),
    Note::new(G4, 1.0),
    Note::new(A4, 1.0),
    Note::new(A4, 1.0),
    Note::new(G4, 2.0),
    // How I wonder what you are!
    Note::new(F4, 1.0),
    Note::new(F4, 1.0),
    Note::new(E4, 1.0),
    Note::new(E4, 1.0),
    Note::new(D4, 1.0),
    Note::new(D4, 1.0),
    Note::new(C4, 2.0),
];

/// Opening melody of "All Star" by Smash Mouth (1999), simplified arrangement.
///
/// The original is in F# major; this arrangement is transposed to C major so
/// it can be played with the natural-note constants above (`C4`…`B4`), the
/// same approach already used for [`TWINKLE_TWINKLE`]. Only the opening vocal
/// phrase ("Somebody once told me the world is gonna roll me / I ain't the
/// sharpest tool in the shed") is included — 22 notes / 16 beats (4 bars of
/// 4/4), not the full song.
pub const ALL_STAR_OPENING: &[Note] = &[
    // Somebody once told me the world is gonna roll me
    Note::new(C4, 0.5),
    Note::new(E4, 0.5),
    Note::new(G4, 0.5),
    Note::new(G4, 0.5),
    Note::new(A4, 0.5),
    Note::new(G4, 1.0),
    Note::new(E4, 0.5),
    Note::new(G4, 0.5),
    Note::new(A4, 0.5),
    Note::new(B4, 0.5),
    Note::new(A4, 0.5),
    Note::new(G4, 0.5),
    Note::new(E4, 1.5),
    // I ain't the sharpest tool in the shed
    Note::new(G4, 1.0),
    Note::new(A4, 0.5),
    Note::new(B4, 0.5),
    Note::new(B4, 1.0),
    Note::new(A4, 0.5),
    Note::new(G4, 1.0),
    Note::new(E4, 0.5),
    Note::new(G4, 1.0),
    Note::new(E4, 2.0),
];

/// Total length of a melody in seconds, at the given seconds-per-beat tempo.
pub fn melody_duration_seconds(notes: &[Note], beat_seconds: f32) -> f32 {
    notes.iter().map(|note| note.beats).sum::<f32>() * beat_seconds
}

/// Synthesizes a melody as 16-bit PCM mono WAV bytes (44-byte RIFF header).
///
/// Each note is a sine wave with a short attack/release envelope so note
/// transitions don't click. `beat_seconds` is the tempo: the duration of one
/// beat (quarter note) in seconds.
pub fn synthesize_melody(notes: &[Note], beat_seconds: f32) -> Vec<u8> {
    let sample_rate = SAMPLE_RATE;
    let total_samples: usize = notes
        .iter()
        .map(|note| (note.beats * beat_seconds * sample_rate as f32).round() as usize)
        .sum();
    let data_size = (total_samples * 2) as u32;

    let mut wav = Vec::with_capacity(44 + data_size as usize);
    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_size).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    // fmt chunk: PCM, mono, 16-bit
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // audio format: PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // channels: mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
                                                 // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());

    // Peak amplitude: leave a little headroom below i16::MAX.
    const AMPLITUDE: f32 = 0.8;

    for note in notes {
        let duration = note.beats * beat_seconds;
        let num_samples = (duration * sample_rate as f32).round() as usize;
        if num_samples == 0 {
            continue;
        }
        // Short fades at both ends of each note avoid audible clicks.
        // Clamp relative to the note length so very short notes can't invert.
        let attack = (0.01f32).min(duration * 0.25);
        let release = (0.05f32).min(duration * 0.25);

        for i in 0..num_samples {
            let t = i as f32 / sample_rate as f32;
            let envelope = if t < attack {
                t / attack
            } else if t > duration - release {
                (duration - t) / release
            } else {
                1.0
            };
            let phase = 2.0 * std::f32::consts::PI * note.frequency_hz * t;
            let sample = (AMPLITUDE * i16::MAX as f32 * phase.sin() * envelope) as i16;
            wav.extend_from_slice(&sample.to_le_bytes());
        }
    }

    wav
}

/// "Twinkle Twinkle Little Star" synthesized at the default tempo.
pub fn twinkle_twinkle_wav() -> Vec<u8> {
    synthesize_melody(TWINKLE_TWINKLE, DEFAULT_BEAT_SECONDS)
}

/// Opening phrase of "All Star" by Smash Mouth (see [`ALL_STAR_OPENING`])
/// synthesized at the default tempo.
pub fn all_star_opening_wav() -> Vec<u8> {
    synthesize_melody(ALL_STAR_OPENING, DEFAULT_BEAT_SECONDS)
}

/// Errors that can occur when opening the audio device or decoding a sound.
#[derive(Debug)]
pub enum SoundboardError {
    /// The default audio output device could not be opened.
    NoAudioDevice(DeviceSinkError),
    /// Synthesized (or supplied) WAV data could not be decoded for playback.
    Decode(DecoderError),
}

impl fmt::Display for SoundboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SoundboardError::NoAudioDevice(e) => write!(f, "no audio output device: {e}"),
            SoundboardError::Decode(e) => write!(f, "could not decode sound: {e}"),
        }
    }
}

impl std::error::Error for SoundboardError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SoundboardError::NoAudioDevice(e) => Some(e),
            SoundboardError::Decode(e) => Some(e),
        }
    }
}

impl From<DeviceSinkError> for SoundboardError {
    fn from(error: DeviceSinkError) -> Self {
        SoundboardError::NoAudioDevice(error)
    }
}

impl From<DecoderError> for SoundboardError {
    fn from(error: DecoderError) -> Self {
        SoundboardError::Decode(error)
    }
}

/// Plays sounds through the default audio output device.
///
/// Keep the `Soundboard` alive while a sound is playing; dropping it closes
/// the audio stream.
pub struct Soundboard {
    sink: MixerDeviceSink,
}

impl Soundboard {
    /// Opens the default audio output device.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::NoAudioDevice`] if no output device is
    /// available or the stream cannot be started.
    pub fn new() -> Result<Self, SoundboardError> {
        Ok(Soundboard {
            sink: DeviceSinkBuilder::open_default_sink()?,
        })
    }

    /// Plays WAV bytes (16-bit PCM, as produced by [`synthesize_melody`]).
    ///
    /// Playback is asynchronous: this returns as soon as the sound has been
    /// queued on the mixer.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the bytes are not a decodable
    /// audio stream.
    pub fn play_wav(&self, wav_bytes: &[u8]) -> Result<(), SoundboardError> {
        let source = Decoder::new(Cursor::new(wav_bytes.to_vec()))?;
        self.sink.mixer().add(source);
        Ok(())
    }

    /// Plays "Twinkle Twinkle Little Star" at the default tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded (not expected in practice, since the bytes are generated here).
    pub fn play_twinkle_twinkle(&self) -> Result<(), SoundboardError> {
        self.play_wav(&twinkle_twinkle_wav())
    }

    /// Plays the opening phrase of "All Star" by Smash Mouth at the default
    /// tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded (not expected in practice, since the bytes are generated here).
    pub fn play_all_star(&self) -> Result<(), SoundboardError> {
        self.play_wav(&all_star_opening_wav())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::Source;

    #[test]
    fn melody_has_expected_notes() {
        assert_eq!(TWINKLE_TWINKLE.len(), 42);
        // Opens and closes on C4; each line ends on a half note.
        assert_eq!(TWINKLE_TWINKLE[0], Note::new(C4, 1.0));
        assert_eq!(TWINKLE_TWINKLE[6], Note::new(G4, 2.0));
        assert_eq!(TWINKLE_TWINKLE[13], Note::new(C4, 2.0));
        assert_eq!(TWINKLE_TWINKLE[41], Note::new(C4, 2.0));
    }

    #[test]
    fn melody_is_48_beats_long() {
        let total_beats: f32 = TWINKLE_TWINKLE.iter().map(|n| n.beats).sum();
        assert_eq!(total_beats, 48.0);
        assert_eq!(
            melody_duration_seconds(TWINKLE_TWINKLE, DEFAULT_BEAT_SECONDS),
            24.0
        );
    }

    #[test]
    fn wav_header_is_valid_and_sized_correctly() {
        let wav = twinkle_twinkle_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");

        let riff_size = u32::from_le_bytes(wav[4..8].try_into().unwrap());
        assert_eq!(riff_size as usize, wav.len() - 8);

        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(data_size, wav.len() - 44);

        // 16-bit mono samples at SAMPLE_RATE for the full 24 s melody.
        let expected_samples = (48.0 * DEFAULT_BEAT_SECONDS * SAMPLE_RATE as f32) as usize;
        assert_eq!(data_size, expected_samples * 2);
    }

    #[test]
    fn synthesized_audio_is_not_silent() {
        let wav = twinkle_twinkle_wav();
        let mut peak: i32 = 0;
        for chunk in wav[44..].as_chunks::<2>().0 {
            let sample = i16::from_le_bytes(*chunk) as i32;
            peak = peak.max(sample.abs());
        }
        // The loudest sample should be well above silence (envelope peak).
        assert!(
            peak > 10_000,
            "peak sample was {peak}, expected audible audio"
        );
    }

    #[test]
    fn synthesized_wav_decodes_with_rodio() {
        // Decoding in memory (no audio hardware needed) proves the WAV bytes
        // are well-formed for the same decoder used during playback.
        let wav = twinkle_twinkle_wav();
        let decoder = Decoder::new(Cursor::new(wav)).unwrap();
        assert_eq!(decoder.channels().get(), 1);
    }

    #[test]
    fn all_star_opening_has_expected_notes() {
        assert_eq!(ALL_STAR_OPENING.len(), 22);
        // "Somebody once told me…" opens on C4 and peaks on B4;
        // the phrase ends on E4.
        assert_eq!(ALL_STAR_OPENING[0], Note::new(C4, 0.5));
        assert_eq!(ALL_STAR_OPENING[9], Note::new(B4, 0.5));
        assert_eq!(ALL_STAR_OPENING[21], Note::new(E4, 2.0));
    }

    #[test]
    fn all_star_opening_is_16_beats_long() {
        let total_beats: f32 = ALL_STAR_OPENING.iter().map(|n| n.beats).sum();
        assert_eq!(total_beats, 16.0);
        assert_eq!(
            melody_duration_seconds(ALL_STAR_OPENING, DEFAULT_BEAT_SECONDS),
            8.0
        );
    }

    #[test]
    fn all_star_wav_header_and_audio() {
        let wav = all_star_opening_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");

        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(data_size, wav.len() - 44);

        // 16-bit mono samples at SAMPLE_RATE for the full 8 s phrase.
        let expected_samples = (16.0 * DEFAULT_BEAT_SECONDS * SAMPLE_RATE as f32) as usize;
        assert_eq!(data_size, expected_samples * 2);

        let mut peak: i32 = 0;
        for chunk in wav[44..].as_chunks::<2>().0 {
            let sample = i16::from_le_bytes(*chunk) as i32;
            peak = peak.max(sample.abs());
        }
        assert!(
            peak > 10_000,
            "peak sample was {peak}, expected audible audio"
        );

        let decoder = Decoder::new(Cursor::new(wav)).unwrap();
        assert_eq!(decoder.channels().get(), 1);
    }
}
