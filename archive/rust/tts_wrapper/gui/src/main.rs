//! `tts_wrapper_gui` — an egui GUI built on the `tts_wrapper` library.
//!
//! The windowed counterpart of the demo binary in `../src/main.rs`
//! (`tts_wrapper`): a voice picker (combo box over the OS voices the
//! library enumerates via `voice_names`, applied with
//! `set_voice_by_name`), a multi-line text box, and a **Speak** button
//! that speaks the typed text with the selected voice (`say_now`, so
//! pressing Speak again re-speaks from the start). A **Stop** button
//! cuts any speech in progress, and **Refresh voices** re-enumerates
//! the OS voices. Speech goes through the operating system's own voices
//! via the [`tts`](https://crates.io/crates/tts) crate, exactly like
//! the library demo.
//!
//! ```sh
//! cargo run -p tts_wrapper_gui              # egui window (from rust/tts_wrapper)
//! cargo run -p tts_wrapper_gui -- --check   # list voices once; exit 1 if no speech service
//! ```
//!
//! On a machine without a speech service (e.g. a Linux container with
//! no Speech Dispatcher daemon) the window still opens and shows that
//! state instead of failing; Speak/Stop are disabled there. Unlike the
//! demo binary it needs a display and the extra system libraries
//! eframe's native backend links against (see `README.MD` in this
//! directory); `--check`/`--help` need neither.
//!
//! The screen state (`TtsGuiApp`) and the pure helpers (log capping,
//! log previews) are kept separate from egui drawing and are covered by
//! unit tests that need no display or speech service, mirroring the
//! microphone GUI's `MicGuiApp` split.

use eframe::egui;
use std::time::Duration;
use tts_wrapper::{Speaker, TtsSpeaker};

/// How many recent events the window keeps in its event log.
const MAX_LOG_LINES: usize = 6;
/// How often the window repaints while speech is playing (so the status
/// flips back to "ready" promptly when the utterance ends).
const REPAINT_DELAY: Duration = Duration::from_millis(150);
/// Text shown in the box when the window first opens.
const DEFAULT_INPUT: &str =
    "Hello from tts wrapper. This is the preferred text-to-speech library in this repository.";
/// Maximum characters of spoken text echoed into one log line.
const LOG_PREVIEW_CHARS: usize = 60;

/// One-line preview of `text` for the event log: whitespace collapsed,
/// truncated to `max_chars` characters (with an ellipsis) when longer.
fn preview(text: &str, max_chars: usize) -> String {
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() > max_chars {
        let cut: String = one_line.chars().take(max_chars).collect();
        format!("{cut}…")
    } else {
        one_line
    }
}

/// State behind the TTS GUI window.
///
/// Holds the live speaker (when an OS speech service is available), the
/// enumerated voice names and the current selection, the text box
/// contents, and a short event log. Action methods (`speak`, `stop`,
/// `select_voice`, `refresh_voices`) do not touch egui, which keeps
/// them unit-testable without a display or speech service;
/// `eframe::App::ui` only draws this state and forwards widget events
/// to it.
struct TtsGuiApp {
    speaker: Option<TtsSpeaker>,
    voices: Vec<String>,
    selected_voice: Option<String>,
    input_text: String,
    /// Whether the engine reported speech in progress on the last poll
    /// (drives the "Speaking…" status and the repaint cadence).
    speaking: bool,
    /// Why no speaker could be created, when `speaker` is `None` because
    /// startup already tried (shown in the status line).
    unavailable: Option<String>,
    log: Vec<String>,
}

impl TtsGuiApp {
    /// An app with no speaker connected and no voices enumerated. The
    /// window this opens in is still fully usable as a showcase of the
    /// "no speech service" state; tests start here.
    fn empty() -> Self {
        TtsGuiApp {
            speaker: None,
            voices: Vec::new(),
            selected_voice: None,
            input_text: DEFAULT_INPUT.to_string(),
            speaking: false,
            unavailable: None,
            log: Vec::new(),
        }
    }

    /// Connects to the OS speech service if one is available and
    /// enumerates its voices, selecting the engine's current voice
    /// (else the first listed one). Without a service the app still
    /// opens, remembering why.
    fn new() -> Self {
        let mut app = TtsGuiApp::empty();
        match TtsSpeaker::new() {
            Ok(speaker) => {
                app.speaker = Some(speaker);
                app.refresh_voices();
            }
            Err(error) => {
                app.unavailable = Some(error.to_string());
                app.log(format!("no speech service available: {error}"));
            }
        }
        app
    }

    fn voice_count(&self) -> usize {
        self.voices.len()
    }

    fn selected_voice(&self) -> Option<&str> {
        self.selected_voice.as_deref()
    }

    /// Whether the Speak button should be active: a speaker is
    /// connected and the text box holds non-whitespace text (the
    /// library would reject empty text anyway).
    fn can_speak(&self) -> bool {
        self.speaker.is_some() && !self.input_text.trim().is_empty()
    }

    /// Whether a speaker is connected (the Stop button's condition).
    fn has_speaker(&self) -> bool {
        self.speaker.is_some()
    }

    fn is_speaking(&self) -> bool {
        self.speaking
    }

    /// One-line status: speaking with the selected voice, ready with
    /// the voice count, or why nothing can be spoken.
    fn status_text(&self) -> String {
        match self.speaker.as_ref() {
            None => match &self.unavailable {
                Some(reason) => format!(
                    "No speech service available ({reason}). Install/enable your OS \
                     speech service — on Linux, the speech-dispatcher daemon."
                ),
                None => "No speech service available. Install/enable your OS speech \
                         service — on Linux, the speech-dispatcher daemon."
                    .to_string(),
            },
            Some(_) if !self.voices.is_empty() => {
                let voice = self.selected_voice.as_deref().unwrap_or("(none selected)");
                if self.speaking {
                    format!("Speaking with '{voice}'…")
                } else {
                    format!(
                        "Ready — '{voice}' selected ({} voice{} available)",
                        self.voice_count(),
                        if self.voice_count() == 1 { "" } else { "s" }
                    )
                }
            }
            Some(_) => "Ready — no voices reported by the OS speech service".to_string(),
        }
    }

    fn log(&mut self, message: String) {
        self.log.push(message);
        let excess = self.log.len().saturating_sub(MAX_LOG_LINES);
        if excess > 0 {
            self.log.drain(..excess);
        }
    }

    /// Re-enumerates the OS voices, keeping the current selection when
    /// it is still listed (else falling back to the engine's current
    /// voice, else the first listed one). A no-op (with a log line)
    /// when no speaker is connected.
    fn refresh_voices(&mut self) {
        let Some(speaker) = self.speaker.as_mut() else {
            self.log("no speech service available — nothing to refresh".to_string());
            return;
        };
        match speaker.voice_names() {
            Ok(names) => {
                let count = names.len();
                // Read the engine's current voice while `speaker` is
                // still borrowed; the fallbacks below only touch `self`.
                let current = speaker
                    .current_voice_name()
                    .ok()
                    .flatten()
                    .filter(|name| names.contains(name));
                self.voices = names;
                // A live speaker means any remembered startup failure
                // is stale.
                self.unavailable = None;
                let selection_still_listed = self
                    .selected_voice
                    .as_ref()
                    .is_some_and(|selected| self.voices.contains(selected));
                if !selection_still_listed {
                    self.selected_voice = current.or_else(|| self.voices.first().cloned());
                }
                self.log(format!("{count} voice(s) available"));
            }
            Err(error) => {
                self.log(format!("could not list voices: {error}"));
            }
        }
    }

    /// Applies a voice selection (the combo box) to the engine. With a
    /// speaker connected, failures are logged and the previous
    /// selection kept. Without one, the choice is still recorded so the
    /// window reflects what the user picked.
    fn select_voice(&mut self, name: &str) {
        match self.speaker.as_mut() {
            Some(speaker) => match speaker.set_voice_by_name(name) {
                Ok(()) => {
                    self.selected_voice = Some(name.to_string());
                    self.log(format!("voice set to '{name}'"));
                }
                Err(error) => {
                    self.log(format!("could not set voice '{name}': {error}"));
                }
            },
            None => {
                self.selected_voice = Some(name.to_string());
                self.log(format!(
                    "voice set to '{name}' (no speech service available)"
                ));
            }
        }
    }

    /// Speaks the text box contents now, interrupting any speech in
    /// progress (so pressing Speak again re-speaks the current text
    /// with the current voice).
    fn speak(&mut self) {
        let text = self.input_text.clone();
        match self.speaker.as_mut() {
            Some(speaker) => match speaker.say_now(&text) {
                Ok(()) => {
                    self.speaking = true;
                    self.log(format!("speaking: {}", preview(&text, LOG_PREVIEW_CHARS)));
                }
                Err(error) => {
                    self.log(format!("could not speak: {error}"));
                }
            },
            None => {
                self.log("no speech service available — text was not spoken".to_string());
            }
        }
    }

    /// Stops any speech in progress and clears the queue.
    fn stop(&mut self) {
        match self.speaker.as_mut() {
            Some(speaker) => match speaker.stop() {
                Ok(()) => {
                    self.speaking = false;
                    self.log("speech stopped".to_string());
                }
                Err(error) => {
                    self.log(format!("could not stop speech: {error}"));
                }
            },
            None => {
                self.log("no speech service available — nothing to stop".to_string());
            }
        }
    }

    /// Polls `is_speaking` so the status line tracks the engine (and
    /// the window repaints while an utterance plays). Cheap and
    /// panic-free without a speaker.
    fn poll_speaking(&mut self) {
        self.speaking = self
            .speaker
            .as_ref()
            .is_some_and(|speaker| speaker.is_speaking().unwrap_or(false));
    }

    /// Draws the whole window content into `ui` (called from `App::ui`).
    fn show(&mut self, ui: &mut egui::Ui) {
        self.poll_speaking();
        if self.is_speaking() {
            ui.ctx().request_repaint_after(REPAINT_DELAY);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("TTS Wrapper GUI");
            ui.label(egui::RichText::new(
                "Windowed (egui) front end for the tts_wrapper library — pick a \
                 voice, type something, press Speak.",
            ));
            ui.separator();

            ui.label(egui::RichText::new(self.status_text()).strong());

            ui.add_space(4.0);
            // Voice picker: a combo box over the enumerated OS voices.
            // The selection is staged in a local and applied after the
            // widget, so `select_voice` can take `&mut self`.
            let voices_snapshot = self.voices.clone();
            let mut staged_selection = self.selected_voice().map(str::to_owned);
            let mut selection_changed = false;
            ui.horizontal(|ui| {
                ui.label("Voice:");
                if voices_snapshot.is_empty() {
                    ui.weak("(no voices available)");
                } else {
                    egui::ComboBox::from_id_salt("tts_voice_picker")
                        .selected_text(staged_selection.as_deref().unwrap_or("(none selected)"))
                        .show_ui(ui, |ui| {
                            for voice in &voices_snapshot {
                                if ui
                                    .selectable_value(
                                        &mut staged_selection,
                                        Some(voice.clone()),
                                        voice,
                                    )
                                    .clicked()
                                {
                                    selection_changed = true;
                                }
                            }
                        });
                }
                if ui.button("Refresh voices").clicked() {
                    self.refresh_voices();
                }
            });
            if selection_changed {
                if let Some(name) = staged_selection.clone() {
                    self.select_voice(&name);
                }
            }

            ui.add_space(4.0);
            ui.label("Text to speak:");
            ui.add(
                egui::TextEdit::multiline(&mut self.input_text)
                    .desired_rows(4)
                    .hint_text("Type text for the selected voice to speak…"),
            );
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.can_speak(), egui::Button::new("🔊 Speak"))
                    .clicked()
                {
                    self.speak();
                }
                if ui
                    .add_enabled(self.has_speaker(), egui::Button::new("⏹ Stop"))
                    .clicked()
                {
                    self.stop();
                }
                if ui.button("Clear").clicked() {
                    self.input_text.clear();
                }
            });
            ui.weak("Ctrl+Enter also speaks. Speak interrupts any speech in progress.");

            if !self.log.is_empty() {
                ui.separator();
                ui.label(egui::RichText::new("Events:").strong());
                for entry in &self.log {
                    ui.label(format!("- {entry}"));
                }
            }

            ui.collapsing("Help", |ui| {
                ui.label(
                    "Pick a voice from the Voice combo box (the operating \
                     system's own text-to-speech voices, enumerated through \
                     the tts_wrapper library), type or paste text into the \
                     box, and press Speak (or Ctrl+Enter) to hear it spoken \
                     aloud. Speaking again interrupts whatever is currently \
                     being said; Stop halts speech and clears the queue. \
                     Refresh voices re-enumerates after voices are \
                     installed/removed. On a machine with no speech service \
                     (for example a Linux container without the \
                     speech-dispatcher daemon) the window still opens and \
                     explains the state, but Speak/Stop stay disabled and \
                     nothing is spoken — see ../README.MD for installing \
                     one.",
                );
            });
        });

        // Ctrl+Enter speaks, from anywhere in the window.
        let speak_key = ui
            .ctx()
            .input(|input| input.modifiers.command && input.key_pressed(egui::Key::Enter));
        if speak_key && self.can_speak() {
            self.speak();
        }
    }
}

impl eframe::App for TtsGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// Opens the egui window. Returns `Err` only if the native window/event
/// loop cannot be created (e.g. no display); a missing speech service
/// is a state shown inside the window, not an error.
fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(560.0, 420.0)),
        ..Default::default()
    };
    eframe::run_native(
        "TTS Wrapper GUI",
        options,
        Box::new(|_creation_context| Ok(Box::new(TtsGuiApp::new()))),
    )
}

/// One-shot, non-interactive voice report (the `--check` mode). Returns
/// the process exit code: `0` when an OS speech service answered (its
/// voices and current voice are printed), `1` otherwise — mirroring
/// `microphone_gui --check` and the demo binary's `--voices`.
fn run_check() -> i32 {
    match TtsSpeaker::new() {
        Ok(speaker) => {
            match speaker.voice_names() {
                Ok(names) if names.is_empty() => {
                    println!("(no voices reported by the OS speech service)");
                }
                Ok(names) => {
                    println!("{} voice(s) available:", names.len());
                    for name in &names {
                        println!("  - {name}");
                    }
                }
                Err(error) => {
                    println!("could not list voices: {error}");
                }
            }
            match speaker.current_voice_name() {
                Ok(Some(name)) => println!("Current voice: {name}"),
                Ok(None) => println!("Current voice: (none reported)"),
                Err(error) => println!("Current voice: unknown ({error})"),
            }
            0
        }
        Err(error) => {
            eprintln!("error: {error}");
            eprintln!(
                "tip: install/enable your OS speech service \
                 (on Linux: the speech-dispatcher daemon)"
            );
            1
        }
    }
}

fn usage() -> &'static str {
    "Usage:\n\
     \x20 tts_wrapper_gui            egui window (default)\n\
     \x20 tts_wrapper_gui --check    list OS voices and the current voice once; exit 1 if no speech service\n\
     \x20 tts_wrapper_gui --help     show this help"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            if let Err(error) = run_gui() {
                eprintln!("could not run the TTS GUI: {error}");
                std::process::exit(1);
            }
        }
        Some("--check" | "check") => std::process::exit(run_check()),
        Some("--help" | "-h" | "help") => println!("{}", usage()),
        Some(other) => {
            eprintln!("Unknown argument '{other}'\n\n{}", usage());
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with_voices() -> TtsGuiApp {
        let mut app = TtsGuiApp::empty();
        app.voices = vec!["Alice".to_string(), "Bob".to_string()];
        app.selected_voice = Some("Alice".to_string());
        app.input_text = "Hello".to_string();
        app
    }

    #[test]
    fn preview_collapses_whitespace_and_truncates_long_text() {
        assert_eq!(preview("  hello \n\t world  ", 60), "hello world");
        assert_eq!(preview("", 60), "");
        let long = "word ".repeat(30);
        let cut = preview(&long, 10);
        assert!(cut.ends_with('…'), "long text should elide: {cut}");
        assert_eq!(cut.chars().count(), 11, "10 chars plus the ellipsis");
        // A multibyte char counts once, not per byte.
        let unicode = preview("héllo wörld this is long", 5);
        assert_eq!(unicode.chars().count(), 6);
    }

    #[test]
    fn empty_app_reports_no_speech_service_and_cannot_speak() {
        let app = TtsGuiApp::empty();
        assert_eq!(app.voice_count(), 0);
        assert_eq!(app.selected_voice(), None);
        assert!(!app.has_speaker());
        assert!(!app.can_speak());
        assert!(!app.is_speaking());
        assert!(app.status_text().contains("No speech service available"));
    }

    #[test]
    fn empty_app_status_names_the_startup_failure_when_remembered() {
        let mut app = TtsGuiApp::empty();
        app.unavailable = Some("speech-dispatcher not running".to_string());
        let status = app.status_text();
        assert!(status.contains("No speech service available"));
        assert!(status.contains("speech-dispatcher not running"));
    }

    #[test]
    fn app_with_voices_but_no_speaker_still_cannot_speak() {
        // Voices enumerated (e.g. restored later) without a live engine:
        // Speak stays disabled on any machine.
        let app = app_with_voices();
        assert_eq!(app.voice_count(), 2);
        assert_eq!(app.selected_voice(), Some("Alice"));
        assert!(!app.can_speak());
    }

    #[test]
    fn speak_and_stop_without_speaker_log_instead_of_panicking() {
        let mut app = TtsGuiApp::empty();
        app.speak();
        app.stop();
        app.poll_speaking();
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("no speech service available")));
        assert!(!app.is_speaking());
    }

    #[test]
    fn select_voice_without_speaker_records_the_choice() {
        let mut app = app_with_voices();
        app.select_voice("Bob");
        assert_eq!(app.selected_voice(), Some("Bob"));
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("voice set to 'Bob'")));
    }

    #[test]
    fn refresh_voices_without_speaker_is_a_noop() {
        let mut app = app_with_voices();
        app.refresh_voices();
        assert_eq!(app.voices, vec!["Alice".to_string(), "Bob".to_string()]);
        assert_eq!(app.selected_voice(), Some("Alice"));
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("nothing to refresh")));
    }

    #[test]
    fn log_is_capped_at_the_last_lines() {
        let mut app = TtsGuiApp::empty();
        for index in 0..(MAX_LOG_LINES + 3) {
            app.log(format!("line {index}"));
        }
        assert_eq!(app.log.len(), MAX_LOG_LINES);
        assert_eq!(app.log[0], "line 3");
        assert_eq!(
            app.log[MAX_LOG_LINES - 1],
            format!("line {}", MAX_LOG_LINES + 2)
        );
    }

    #[test]
    fn default_input_text_is_the_demo_sentence() {
        let app = TtsGuiApp::empty();
        assert!(app.input_text.contains("tts wrapper"));
    }

    #[test]
    fn usage_lists_window_check_and_help_modes() {
        let usage = usage();
        assert!(usage.contains("tts_wrapper_gui"));
        assert!(usage.contains("--check"));
        assert!(usage.contains("--help"));
    }

    #[test]
    fn run_check_never_panics_without_a_speech_service() {
        // Exit code is machine-dependent (0 with a speech service, 1
        // without); the contract is simply that it returns one of them.
        let code = run_check();
        assert!(code == 0 || code == 1, "unexpected exit code {code}");
    }
}
