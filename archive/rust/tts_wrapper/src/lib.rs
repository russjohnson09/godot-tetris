//! `tts_wrapper` — a small, uniform wrapper over the [`tts`] crate.
//!
//! The upstream [`tts`](https://crates.io/crates/tts) crate is the
//! **preferred text-to-speech library in this repository** for spoken
//! output: it speaks with the operating system's own voices (SAPI/WinRT
//! on Windows, AppKit/AVFoundation on macOS/iOS, Speech Dispatcher on
//! Linux, JNI on Android — see <https://docs.rs/tts/latest/tts/>), so
//! speech sounds natural, follows the user's OS voice settings, and
//! needs no bundled synthesizer or voice data in the binary.
//!
//! This crate does not reimplement synthesis. It wraps `tts::Tts`
//! behind one small [`Speaker`] trait and adds the pieces every caller
//! in this repo kept needing:
//!
//! - [`TtsSpeaker`] — the real OS-voice speaker (`tts::Tts::default()`),
//!   with `say` (queued) and `say_now` (interrupting) plus rate and
//!   voice-selection helpers (`voice_names`, `current_voice_name`,
//!   `set_voice_by_name`).
//! - [`SilentSpeaker`] — a speaker that makes no sound but records what
//!   it was asked to say. Used by tests and headless runs, and as the
//!   fallback when no OS speech service is available (e.g. a Linux
//!   container without a running Speech Dispatcher daemon, where
//!   `tts::Tts::default()` fails).
//! - [`best_effort_speaker`] — tries the OS voices first and falls back
//!   to [`SilentSpeaker`], so a game can always "speak" its instructions
//!   and simply be quiet on machines with no speech service.
//!
//! For *offline WAV generation* (no OS speech service required), see
//! the sibling crate `rust/speech_synthesis/`, which synthesizes WAV
//! bytes with a pure-Rust eSpeak NG port. The two crates are
//! complementary: `tts_wrapper` for live spoken output through the OS,
//! `speech_synthesis` for rendered audio files.
//!
//! # Example
//!
//! ```no_run
//! use tts_wrapper::Speaker;
//!
//! let mut speaker = tts_wrapper::TtsSpeaker::new()?;
//! speaker.say("Hello, world")?;        // queued, non-interrupting
//! speaker.say_now("Listen to this")?;  // interrupts current speech
//! # Ok::<(), tts_wrapper::TtsWrapperError>(())
//! ```
//!
//! Or, in a game or tool that must also run headless:
//!
//! ```no_run
//! use tts_wrapper::Speaker;
//!
//! let mut speaker = tts_wrapper::best_effort_speaker();
//! speaker.say("Your turn")?;
//! # Ok::<(), tts_wrapper::TtsWrapperError>(())
//! ```

use std::fmt;

/// Errors reported by this crate: a direct wrap of `tts::Error` plus
/// empty-text and unknown-voice guards, so callers have one error type
/// to handle.
#[derive(Debug)]
pub enum TtsWrapperError {
    /// The underlying `tts` crate failed (no speech service, unsupported
    /// feature on this platform, rate/pitch/volume out of range, ...).
    Tts(tts::Error),
    /// `speak` was called with empty (or whitespace-only) text.
    EmptyText,
    /// A voice was selected by a name that no available voice carries
    /// (see [`TtsSpeaker::voice_names`] / [`TtsSpeaker::set_voice_by_name`]).
    VoiceNotFound(String),
}

impl fmt::Display for TtsWrapperError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TtsWrapperError::Tts(e) => write!(f, "text-to-speech failed: {e}"),
            TtsWrapperError::EmptyText => write!(f, "cannot speak empty text"),
            TtsWrapperError::VoiceNotFound(name) => write!(f, "no such voice: '{name}'"),
        }
    }
}

impl std::error::Error for TtsWrapperError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TtsWrapperError::Tts(e) => Some(e),
            TtsWrapperError::EmptyText | TtsWrapperError::VoiceNotFound(_) => None,
        }
    }
}

impl From<tts::Error> for TtsWrapperError {
    fn from(error: tts::Error) -> Self {
        TtsWrapperError::Tts(error)
    }
}

fn check_text(text: &str) -> Result<(), TtsWrapperError> {
    if text.trim().is_empty() {
        return Err(TtsWrapperError::EmptyText);
    }
    Ok(())
}

/// Anything that can speak text aloud: the OS-voice speaker, a silent
/// recording speaker for tests/headless fallbacks, etc.
///
/// Implementations queue speech asynchronously where the platform
/// allows it; [`Speaker::say_now`] instead interrupts whatever is
/// currently being spoken.
pub trait Speaker {
    /// Queues `text` to be spoken without interrupting current speech.
    fn say(&mut self, text: &str) -> Result<(), TtsWrapperError>;
    /// Speaks `text` now, interrupting any speech in progress.
    fn say_now(&mut self, text: &str) -> Result<(), TtsWrapperError>;
    /// Stops any speech in progress and clears the queue.
    fn stop(&mut self) -> Result<(), TtsWrapperError>;
}

/// Speaks with the operating system's own voices, via [`tts::Tts`].
///
/// Keep the speaker alive while speech is playing; dropping it stops
/// the underlying engine.
pub struct TtsSpeaker {
    inner: tts::Tts,
}

impl TtsSpeaker {
    /// Creates a speaker using the platform's default TTS backend and
    /// default voice.
    ///
    /// # Errors
    ///
    /// Returns [`TtsWrapperError::Tts`] if no speech service is
    /// available on this machine (for example, no Speech Dispatcher
    /// daemon on Linux). Use [`best_effort_speaker`] to fall back to
    /// silence in that case.
    pub fn new() -> Result<Self, TtsWrapperError> {
        Ok(TtsSpeaker {
            inner: tts::Tts::default()?,
        })
    }

    /// Whether the engine is currently speaking.
    pub fn is_speaking(&self) -> Result<bool, TtsWrapperError> {
        Ok(self.inner.is_speaking()?)
    }

    /// Names of the voices available on this machine.
    pub fn voice_names(&self) -> Result<Vec<String>, TtsWrapperError> {
        Ok(self.inner.voices()?.iter().map(|v| v.name()).collect())
    }

    /// Name of the voice currently selected for speaking, if the engine
    /// reports one (`None` on backends that do not track a current voice).
    pub fn current_voice_name(&self) -> Result<Option<String>, TtsWrapperError> {
        Ok(self.inner.voice()?.map(|voice| voice.name()))
    }

    /// Selects the speaking voice by the exact name reported by
    /// [`Self::voice_names`].
    ///
    /// # Errors
    ///
    /// Returns [`TtsWrapperError::VoiceNotFound`] when no available voice
    /// carries `name`, or [`TtsWrapperError::Tts`] when the engine cannot
    /// list voices or apply the selection (some backends report voice
    /// setting as unsupported).
    pub fn set_voice_by_name(&mut self, name: &str) -> Result<(), TtsWrapperError> {
        let voices = self.inner.voices()?;
        let Some(voice) = voices.iter().find(|voice| voice.name() == name) else {
            return Err(TtsWrapperError::VoiceNotFound(name.to_string()));
        };
        self.inner.set_voice(voice)?;
        Ok(())
    }

    /// Sets the speaking rate (the upstream engine clamps to its
    /// `min_rate`/`max_rate` range).
    pub fn set_rate(&mut self, rate: f32) -> Result<(), TtsWrapperError> {
        self.inner.set_rate(rate)?;
        Ok(())
    }

    /// The engine's normal speaking rate, for scaling [`Self::set_rate`].
    pub fn normal_rate(&self) -> f32 {
        self.inner.normal_rate()
    }
}

impl Speaker for TtsSpeaker {
    fn say(&mut self, text: &str) -> Result<(), TtsWrapperError> {
        self.speak(text, false)
    }

    fn say_now(&mut self, text: &str) -> Result<(), TtsWrapperError> {
        self.speak(text, true)
    }

    fn stop(&mut self) -> Result<(), TtsWrapperError> {
        self.inner.stop()?;
        Ok(())
    }
}

impl TtsSpeaker {
    fn speak(&mut self, text: &str, interrupt: bool) -> Result<(), TtsWrapperError> {
        check_text(text)?;
        self.inner.speak(text.to_string(), interrupt)?;
        Ok(())
    }
}

/// A speaker that produces no sound and records what it was asked to
/// say.
///
/// This is the test/headless implementation of [`Speaker`]: tests can
/// assert on the exact instructions a game tried to speak, and CI
/// runners (no speech daemon, no audio hardware) can exercise the same
/// code paths as a spoken run.
#[derive(Clone, Debug, Default)]
pub struct SilentSpeaker {
    spoken: Vec<String>,
}

impl SilentSpeaker {
    pub fn new() -> SilentSpeaker {
        SilentSpeaker { spoken: Vec::new() }
    }

    /// Every text passed to `say`/`say_now`, in order.
    pub fn spoken_messages(&self) -> &[String] {
        &self.spoken
    }
}

impl Speaker for SilentSpeaker {
    fn say(&mut self, text: &str) -> Result<(), TtsWrapperError> {
        self.record(text)
    }

    fn say_now(&mut self, text: &str) -> Result<(), TtsWrapperError> {
        self.record(text)
    }

    fn stop(&mut self) -> Result<(), TtsWrapperError> {
        Ok(())
    }
}

impl SilentSpeaker {
    fn record(&mut self, text: &str) -> Result<(), TtsWrapperError> {
        check_text(text)?;
        self.spoken.push(text.to_string());
        Ok(())
    }
}

/// Returns an OS-voice [`TtsSpeaker`] if a speech service is available
/// on this machine, otherwise a [`SilentSpeaker`] that records instead
/// of speaking.
///
/// Games and demos run this way speak their instructions through the
/// `tts` library wherever possible and degrade to silence (the text is
/// still shown on screen by the caller) in containers or on machines
/// without speech services installed.
pub fn best_effort_speaker() -> Box<dyn Speaker + Send> {
    match TtsSpeaker::new() {
        Ok(speaker) => Box::new(speaker),
        Err(_) => Box::new(SilentSpeaker::new()),
    }
}

/// Speaks `text` once with a temporary OS-voice speaker, interrupting
/// any current speech, without keeping a speaker around.
///
/// # Errors
///
/// Returns [`TtsWrapperError::EmptyText`] for empty text, or
/// [`TtsWrapperError::Tts`] if no speech service is available.
pub fn speak_once(text: &str) -> Result<(), TtsWrapperError> {
    TtsSpeaker::new()?.say_now(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_speaker_records_messages_in_order() {
        let mut speaker = SilentSpeaker::new();
        speaker.say("Hello").expect("say should succeed");
        speaker.say_now("Listen").expect("say_now should succeed");
        speaker.stop().expect("stop should succeed");
        assert_eq!(
            speaker.spoken_messages(),
            ["Hello".to_string(), "Listen".to_string()]
        );
    }

    #[test]
    fn empty_text_is_rejected() {
        let mut speaker = SilentSpeaker::new();
        assert!(matches!(speaker.say(""), Err(TtsWrapperError::EmptyText)));
        assert!(matches!(
            speaker.say("   "),
            Err(TtsWrapperError::EmptyText)
        ));
        assert!(speaker.spoken_messages().is_empty());
    }

    #[test]
    fn best_effort_speaker_is_usable_headless() {
        // On a machine with a speech service this speaks aloud; on a
        // headless CI runner it must still succeed silently.
        let mut speaker = best_effort_speaker();
        speaker
            .say("Hello")
            .expect("best-effort say should succeed");
    }

    #[test]
    fn error_display_mentions_the_failure() {
        let text = TtsWrapperError::EmptyText.to_string();
        assert!(text.contains("empty"), "unexpected message: {text}");
    }

    #[test]
    fn voice_not_found_display_names_the_voice() {
        let text = TtsWrapperError::VoiceNotFound("GLaDOS".to_string()).to_string();
        assert!(
            text.contains("GLaDOS") && text.contains("voice"),
            "unexpected message: {text}"
        );
    }

    #[test]
    fn set_voice_by_name_selects_a_listed_voice() {
        // Headless-safe: without a speech service there is nothing to
        // select (the same skip-if-unavailable contract as the GUI tests
        // in `rust/tts_wrapper/gui/`). With one, an unknown name must be
        // rejected and a listed name must become the current voice.
        if let Ok(mut speaker) = TtsSpeaker::new() {
            if let Ok(names) = speaker.voice_names() {
                match speaker.set_voice_by_name("__no_such_voice__") {
                    Err(TtsWrapperError::VoiceNotFound(_)) => {}
                    Ok(()) => panic!("unknown voice must not be accepted"),
                    Err(e) => panic!("expected VoiceNotFound, got {e}"),
                }
                if let Some(first) = names.first() {
                    speaker
                        .set_voice_by_name(first)
                        .expect("a listed voice should be selectable");
                    assert_eq!(
                        speaker
                            .current_voice_name()
                            .expect("current voice should be readable")
                            .as_deref(),
                        Some(first.as_str())
                    );
                }
            }
        }
    }
}
