//! `speech_synthesis` — a small, sharable text-to-speech library.
//!
//! It turns text into speech fully offline: text is synthesized into
//! 22 050 Hz mono 16-bit PCM (or ready-to-write WAV bytes) by the pure-Rust
//! [`espeak-ng`](https://crates.io/crates/espeak-ng) port of eSpeak NG, with
//! the English phoneme tables and dictionary embedded in the binary, and can
//! optionally be played back through the default audio output device (via
//! the `rodio` crate, the same audio backend as `rust/soundboard`).
//!
//! The pure-Rust eSpeak NG port was chosen over the other Rust speech
//! options (OS speech services via `tts`, native `libespeak-ng` bindings,
//! ONNX/Candle neural engines) because it is the easiest to use *without*
//! any OS-specific dependencies — no system libraries, no daemons, no model
//! downloads — and stays small. See `README.MD` in this directory for the
//! full library research and rationale.
//!
//! The crate is built as both a shared library (`cdylib`) and a normal Rust
//! library (`rlib`), so it can be linked from other Rust projects in this
//! workspace or loaded by non-Rust tools.
//!
//! # Example
//!
//! ```no_run
//! use speech_synthesis::SpeechSynthesizer;
//!
//! // Synthesize to WAV bytes — no audio hardware involved:
//! let synth = SpeechSynthesizer::new()?;
//! let wav: Vec<u8> = synth.synthesize_wav("Hello, world")?;
//! # Ok::<(), speech_synthesis::SpeechError>(())
//! ```
//!
//! Or speak out loud through the default audio device:
//!
//! ```no_run
//! use speech_synthesis::Speaker;
//!
//! if let Ok(speaker) = Speaker::new() {
//!     let _ = speaker.say("Hello, world");
//! }
//! ```

use rodio::decoder::DecoderError;
use rodio::{Decoder, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink};
use std::fmt;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Sample rate (Hz) of synthesized audio: eSpeak NG's fixed output rate.
pub const SAMPLE_RATE: u32 = 22_050;

/// Default voice/language code (English). Only `en` data is embedded by
/// default (the `bundled-data-en` feature); see `README.MD` for how to add
/// more languages.
pub const DEFAULT_LANGUAGE: &str = "en";

/// Errors reported by this crate.
#[derive(Debug)]
pub enum SpeechError {
    /// The embedded eSpeak NG data could not be prepared (e.g. the temp
    /// directory is not writable).
    Data(std::io::Error),
    /// Synthesis failed (unknown language, corrupt data, ...).
    Synthesis(espeak_ng::Error),
    /// No audio output device is available (playback only).
    NoAudioDevice(DeviceSinkError),
    /// WAV bytes could not be decoded (playback only).
    Decode(DecoderError),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpeechError::Data(e) => write!(f, "could not prepare speech data: {e}"),
            SpeechError::Synthesis(e) => write!(f, "speech synthesis failed: {e}"),
            SpeechError::NoAudioDevice(e) => write!(f, "no audio output device: {e}"),
            SpeechError::Decode(e) => write!(f, "could not decode sound: {e}"),
        }
    }
}

impl std::error::Error for SpeechError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SpeechError::Data(e) => Some(e),
            SpeechError::Synthesis(e) => Some(e),
            SpeechError::NoAudioDevice(e) => Some(e),
            SpeechError::Decode(e) => Some(e),
        }
    }
}

impl From<std::io::Error> for SpeechError {
    fn from(error: std::io::Error) -> Self {
        SpeechError::Data(error)
    }
}

impl From<espeak_ng::Error> for SpeechError {
    fn from(error: espeak_ng::Error) -> Self {
        SpeechError::Synthesis(error)
    }
}

impl From<DeviceSinkError> for SpeechError {
    fn from(error: DeviceSinkError) -> Self {
        SpeechError::NoAudioDevice(error)
    }
}

impl From<DecoderError> for SpeechError {
    fn from(error: DecoderError) -> Self {
        SpeechError::Decode(error)
    }
}

/// Returns a directory holding the embedded eSpeak NG data files,
/// extracting them on first use.
///
/// The pure-Rust engine reads its phoneme/dictionary data from files, so
/// the embedded data is written out once to a per-process temp directory
/// (`$TMPDIR/speech_synthesis-espeak-ng-data-<pid>`; the pid keeps
/// concurrent processes from clobbering each other, and the files are
/// identical anyway). The directory is intentionally left in place — the
/// OS reclaims temp space, and other threads/processes may still be using
/// it.
fn bundled_data_dir() -> Result<PathBuf, SpeechError> {
    static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
    if let Some(dir) = DATA_DIR.get() {
        return Ok(dir.clone());
    }
    let dir = std::env::temp_dir().join(format!(
        "speech_synthesis-espeak-ng-data-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir)?;
    espeak_ng::install_bundled_languages(&dir, espeak_ng::bundled_languages())?;
    Ok(DATA_DIR.get_or_init(|| dir).clone())
}

/// A text-to-speech synthesizer for one voice/language.
///
/// Synthesis is fully offline and needs no audio hardware: it produces
/// 22 050 Hz mono 16-bit PCM (see [`SpeechSynthesizer::synthesize_pcm`]) or
/// WAV bytes ([`SpeechSynthesizer::synthesize_wav`]). Keep the synthesizer
/// alive while synthesizing; dropping it frees the engine.
pub struct SpeechSynthesizer {
    engine: espeak_ng::EspeakNg,
}

impl SpeechSynthesizer {
    /// Creates a synthesizer for the default (English) voice.
    ///
    /// # Errors
    ///
    /// Returns [`SpeechError::Data`] if the embedded data cannot be written
    /// to the temp directory, or [`SpeechError::Synthesis`] if the voice
    /// cannot be started.
    pub fn new() -> Result<Self, SpeechError> {
        Self::with_language(DEFAULT_LANGUAGE)
    }

    /// Creates a synthesizer for the given language/voice code (e.g. `"en"`,
    /// `"en-us"`). Only languages whose data was compiled in (currently
    /// English — see the `bundled-data-<lang>` features) can be used.
    ///
    /// # Errors
    ///
    /// Returns [`SpeechError::Data`] if the embedded data cannot be
    /// prepared, or [`SpeechError::Synthesis`] if the voice is unknown or
    /// cannot be started.
    pub fn with_language(language: &str) -> Result<Self, SpeechError> {
        let data_dir = bundled_data_dir()?;
        Ok(SpeechSynthesizer {
            engine: espeak_ng::EspeakNg::with_data_dir(language, &data_dir)?,
        })
    }

    /// Synthesizes `text` into mono 16-bit PCM samples plus the sample rate
    /// (always [`SAMPLE_RATE`] Hz). Empty text synthesizes to empty audio.
    ///
    /// # Errors
    ///
    /// Returns [`SpeechError::Synthesis`] if the engine fails.
    pub fn synthesize_pcm(&self, text: &str) -> Result<(Vec<i16>, u32), SpeechError> {
        Ok(self.engine.synth(text)?)
    }

    /// Synthesizes `text` into 16-bit PCM mono WAV bytes (44-byte RIFF
    /// header), ready to write to a `.wav` file or play via
    /// [`Speaker::play_wav`].
    ///
    /// # Errors
    ///
    /// Returns [`SpeechError::Synthesis`] if the engine fails.
    pub fn synthesize_wav(&self, text: &str) -> Result<Vec<u8>, SpeechError> {
        let (samples, rate) = self.synthesize_pcm(text)?;
        Ok(pcm_to_wav(&samples, rate))
    }
}

/// Synthesizes `text` with the default voice into mono 16-bit PCM samples
/// plus the sample rate ([`SAMPLE_RATE`] Hz), without keeping a
/// [`SpeechSynthesizer`] around.
///
/// # Errors
///
/// Returns [`SpeechError::Data`] or [`SpeechError::Synthesis`] if the
/// engine cannot be started or fails.
pub fn synthesize_pcm(text: &str) -> Result<(Vec<i16>, u32), SpeechError> {
    SpeechSynthesizer::new()?.synthesize_pcm(text)
}

/// Synthesizes `text` with the default voice into 16-bit PCM mono WAV
/// bytes (44-byte RIFF header), without keeping a [`SpeechSynthesizer`]
/// around.
///
/// # Errors
///
/// Returns [`SpeechError::Data`] or [`SpeechError::Synthesis`] if the
/// engine cannot be started or fails.
pub fn synthesize_wav(text: &str) -> Result<Vec<u8>, SpeechError> {
    SpeechSynthesizer::new()?.synthesize_wav(text)
}

/// Wraps mono 16-bit PCM samples in a WAV container (44-byte RIFF header).
pub fn pcm_to_wav(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_size = (samples.len() * 2) as u32;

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

    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

/// Speaks synthesized text through the default audio output device.
///
/// Keep the `Speaker` alive while a sound is playing; dropping it closes
/// the audio stream.
pub struct Speaker {
    synthesizer: SpeechSynthesizer,
    sink: MixerDeviceSink,
}

impl Speaker {
    /// Opens the default audio output device and a default-voice
    /// synthesizer.
    ///
    /// # Errors
    ///
    /// Returns [`SpeechError::NoAudioDevice`] if no output device is
    /// available or the stream cannot be started, or
    /// [`SpeechError::Data`] / [`SpeechError::Synthesis`] if the
    /// synthesizer cannot be started.
    pub fn new() -> Result<Self, SpeechError> {
        Ok(Speaker {
            synthesizer: SpeechSynthesizer::new()?,
            sink: DeviceSinkBuilder::open_default_sink()?,
        })
    }

    /// Synthesizes `text` and queues it for playback.
    ///
    /// Playback is asynchronous: this returns as soon as the speech has
    /// been queued on the mixer.
    ///
    /// # Errors
    ///
    /// Returns [`SpeechError::Synthesis`], [`SpeechError::Data`] or
    /// [`SpeechError::Decode`] if synthesis or playback setup fails.
    pub fn say(&self, text: &str) -> Result<(), SpeechError> {
        let wav = self.synthesizer.synthesize_wav(text)?;
        self.play_wav(&wav)
    }

    /// Plays WAV bytes (16-bit PCM, as produced by
    /// [`SpeechSynthesizer::synthesize_wav`]).
    ///
    /// Playback is asynchronous: this returns as soon as the sound has been
    /// queued on the mixer.
    ///
    /// # Errors
    ///
    /// Returns [`SpeechError::Decode`] if the bytes are not a decodable
    /// audio stream.
    pub fn play_wav(&self, wav_bytes: &[u8]) -> Result<(), SpeechError> {
        let source = Decoder::new(Cursor::new(wav_bytes.to_vec()))?;
        self.sink.mixer().add(source);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::{Decoder, Source};

    fn assert_nonsilent(samples: &[i16]) {
        assert!(!samples.is_empty(), "expected synthesized samples");
        // Speech at the default volume is far louder than this; anything
        // near zero everywhere means the engine produced silence (e.g.
        // missing dictionary data), which is exactly what these tests
        // must catch.
        let peak = samples
            .iter()
            .map(|s| i32::from(*s).abs())
            .max()
            .unwrap_or(0);
        assert!(peak > 100, "expected non-silent audio, peak was {peak}");
    }

    #[test]
    fn synthesizes_non_silent_pcm() {
        let synth = SpeechSynthesizer::new().expect("synthesizer should start");
        let (samples, rate) = synth
            .synthesize_pcm("Hello world")
            .expect("synthesis should succeed");
        assert_eq!(rate, SAMPLE_RATE);
        assert_nonsilent(&samples);
    }

    #[test]
    fn one_shot_pcm_matches_engine() {
        let (samples, rate) = synthesize_pcm("Hello world").expect("one-shot synth");
        assert_eq!(rate, SAMPLE_RATE);
        assert_nonsilent(&samples);
    }

    #[test]
    fn wav_header_is_valid() {
        let synth = SpeechSynthesizer::new().expect("synthesizer should start");
        let wav = synth
            .synthesize_wav("Hello world")
            .expect("synthesis should succeed");
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(u16::from_le_bytes([wav[20], wav[21]]), 1, "PCM format");
        assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 1, "mono");
        assert_eq!(
            u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
            SAMPLE_RATE,
            "sample rate"
        );
        assert_eq!(u16::from_le_bytes([wav[34], wav[35]]), 16, "bits/sample");
        assert_eq!(&wav[36..40], b"data");
        let data_size = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
        assert_eq!(wav.len(), 44 + data_size, "data chunk size matches");
        assert!(data_size > 0, "expected audio data");
    }

    #[test]
    fn rodio_can_decode_synthesized_wav() {
        let wav = synthesize_wav("Hello world").expect("synthesis should succeed");
        let source = Decoder::new(Cursor::new(wav)).expect("rodio should decode our WAV");
        let duration = source.total_duration().expect("known duration");
        assert!(
            duration.as_secs_f64() > 0.1,
            "expected audible-length audio"
        );
    }

    #[test]
    fn empty_text_synthesizes_to_empty_wav() {
        let (samples, _rate) = synthesize_pcm("").expect("empty text should synthesize");
        assert!(samples.is_empty());
        let wav = synthesize_wav("").expect("empty text should synthesize");
        assert_eq!(wav.len(), 44, "header-only WAV");
    }
}
