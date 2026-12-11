//! `a4_virtual_mic_gui` — an egui GUI built on the `a4_virtual_mic` library.
//!
//! This is the windowed counterpart of the terminal and CLI front ends in
//! `../`: it controls creating and stopping the PulseAudio/PipeWire virtual
//! microphone (`VirtualMicrophone`), streaming a constant A4 (440 Hz) tone
//! into it (`A4PaplayPlayer`), listening in on a real microphone instead
//! (`MicPassthrough` loopback into the virtual sink), playing A4 to the
//! default speakers as a fallback (`A4Speaker`), adjusting amplitude, and
//! inspecting sound-server and virtual-mic status (`pactl`, `paplay`,
//! `server_reachable`, `virtual_source_present`).
//!
//! ```sh
//! cargo run -p a4_virtual_mic_gui              # egui window (from rust/microphone)
//! cargo run -p a4_virtual_mic_gui -- --check   # print status report once; exit 1 if server/pactl missing
//! ```
//!
//! On a machine without `pactl` or a running sound server (such as Windows
//! or headless CI), the window still opens and shows that state rather
//! than failing.

use a4_virtual_mic::{
    pactl_available, paplay_available, server_reachable, virtual_source_present, A4PaplayPlayer,
    A4Speaker, MicPassthrough, VirtualMicConfig, VirtualMicrophone, A4_FREQUENCY_HZ,
    DEFAULT_AMPLITUDE, DEFAULT_SAMPLE_RATE,
};
use eframe::egui;

/// How many recent events the window keeps in its event log.
const MAX_LOG_LINES: usize = 8;

/// Clamps an amplitude to `0.0..=1.0`, falling back to
/// [`DEFAULT_AMPLITUDE`] for a non-finite value.
fn clamp_amplitude(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        DEFAULT_AMPLITUDE
    }
}

/// The microphone source typed into the listening field: the trimmed
/// text, or `None` when blank (meaning "the sound server's default
/// source", resolved later by `MicPassthrough::start_from_default`).
fn requested_mic_source(input: &str) -> Option<&str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// State behind the virtual microphone GUI window.
struct A4VirtualMicGuiApp {
    config: VirtualMicConfig,
    mic: Option<VirtualMicrophone>,
    player: Option<A4PaplayPlayer>,
    passthrough: Option<MicPassthrough>,
    mic_source_input: String,
    speaker: Option<A4Speaker>,
    amplitude: f32,
    pactl_ok: bool,
    paplay_ok: bool,
    server_ok: bool,
    source_present: bool,
    log: Vec<String>,
}

impl A4VirtualMicGuiApp {
    /// An app with no virtual mic loaded and no streaming started.
    fn empty() -> Self {
        A4VirtualMicGuiApp {
            config: VirtualMicConfig::default(),
            mic: None,
            player: None,
            passthrough: None,
            mic_source_input: String::new(),
            speaker: None,
            amplitude: DEFAULT_AMPLITUDE,
            pactl_ok: false,
            paplay_ok: false,
            server_ok: false,
            source_present: false,
            log: Vec::new(),
        }
    }

    /// An initialized app that checks system readiness on startup.
    fn new() -> Self {
        let mut app = A4VirtualMicGuiApp::empty();
        app.refresh_status();
        app.log("A4 Virtual Microphone GUI ready".to_string());
        app
    }

    fn is_mic_created(&self) -> bool {
        self.mic.is_some()
    }

    fn is_streaming(&self) -> bool {
        self.player
            .as_ref()
            .map(A4PaplayPlayer::is_streaming)
            .unwrap_or(false)
    }

    fn is_listening(&self) -> bool {
        self.passthrough.is_some()
    }

    fn is_speaker_on(&self) -> bool {
        self.speaker.is_some()
    }

    fn log(&mut self, message: String) {
        self.log.push(message);
        let excess = self.log.len().saturating_sub(MAX_LOG_LINES);
        if excess > 0 {
            self.log.drain(..excess);
        }
    }

    /// Re-checks `pactl`, `paplay`, sound server reachability, and whether
    /// the virtual source is present.
    fn refresh_status(&mut self) {
        self.pactl_ok = pactl_available();
        self.paplay_ok = paplay_available();
        self.server_ok = self.pactl_ok && server_reachable();
        self.source_present = if self.server_ok {
            virtual_source_present(&self.config.source_name)
        } else {
            false
        };
    }

    /// Creates the virtual microphone in the sound server.
    fn create_virtual_mic(&mut self) {
        if self.is_mic_created() {
            return;
        }
        match VirtualMicrophone::create(&self.config) {
            Ok(mic) => {
                let sink_id = mic.sink_module_id();
                let source_id = mic.source_module_id();
                self.log(format!(
                    "created virtual mic '{}' (sink module {}, source module {})",
                    self.config.description, sink_id, source_id
                ));
                self.mic = Some(mic);
                self.refresh_status();
            }
            Err(error) => {
                self.log(format!("could not create virtual mic: {error}"));
            }
        }
    }

    /// Stops and unloads the virtual microphone.
    fn stop_virtual_mic(&mut self) {
        self.stop_listening();
        self.stop_streaming();
        if let Some(mic) = self.mic.take() {
            match mic.stop() {
                Ok(()) => {
                    self.log("stopped and unloaded virtual microphone".to_string());
                }
                Err(error) => {
                    self.log(format!("error unloading virtual mic: {error}"));
                }
            }
        }
        self.refresh_status();
    }

    fn toggle_virtual_mic(&mut self) {
        if self.is_mic_created() {
            self.stop_virtual_mic();
        } else {
            self.create_virtual_mic();
        }
    }

    /// Starts streaming constant A4 into the virtual sink.
    fn start_streaming(&mut self) {
        if self.is_streaming() {
            return;
        }
        if !self.is_mic_created() {
            self.create_virtual_mic();
            if !self.is_mic_created() {
                return;
            }
        }
        // One feed at a time: the tone replaces any microphone relay.
        self.stop_listening();
        match A4PaplayPlayer::to_sink(
            Some(&self.config.sink_name),
            DEFAULT_SAMPLE_RATE,
            self.amplitude,
        ) {
            Ok(player) => {
                self.player = Some(player);
                self.log(format!(
                    "streaming constant A4 ({:.0} Hz) into sink '{}'",
                    A4_FREQUENCY_HZ, self.config.sink_name
                ));
            }
            Err(error) => {
                self.log(format!("could not start A4 stream: {error}"));
            }
        }
    }

    /// Stops streaming A4 into the virtual sink.
    fn stop_streaming(&mut self) {
        if let Some(player) = self.player.take() {
            let _ = player.stop();
            self.log("stopped A4 streaming".to_string());
        }
    }

    fn toggle_streaming(&mut self) {
        if self.is_streaming() {
            self.stop_streaming();
        } else {
            self.start_streaming();
        }
    }

    /// Starts listening in on a real microphone and feeding its output
    /// into the virtual mic instead of the A4 tone: the named source
    /// from the text field, or the sound server's default source when
    /// the field is blank. Creates the virtual mic first if needed,
    /// and stops the A4 stream (one feed at a time).
    fn start_listening(&mut self) {
        if self.is_listening() {
            return;
        }
        if !self.is_mic_created() {
            self.create_virtual_mic();
            if !self.is_mic_created() {
                return;
            }
        }
        let requested = requested_mic_source(&self.mic_source_input).map(str::to_string);
        match MicPassthrough::start_from_default(&self.config, requested.as_deref()) {
            Ok(relay) => {
                let source = relay.source_name().to_string();
                self.passthrough = Some(relay);
                self.stop_streaming();
                self.log(format!(
                    "listening in on microphone '{source}' — the virtual mic now carries it"
                ));
            }
            Err(error) => {
                self.log(format!("could not listen in on a microphone: {error}"));
            }
        }
    }

    /// Stops listening in on a microphone (unloads the loopback).
    fn stop_listening(&mut self) {
        if let Some(relay) = self.passthrough.take() {
            match relay.stop() {
                Ok(()) => self.log(format!(
                    "stopped listening in on microphone '{}'",
                    relay.source_name()
                )),
                Err(error) => self.log(format!(
                    "error stopping microphone relay '{}': {error}",
                    relay.source_name()
                )),
            }
        }
    }

    fn toggle_listening(&mut self) {
        if self.is_listening() {
            self.stop_listening();
        } else {
            self.start_listening();
        }
    }

    /// Starts playing A4 to speakers as a fallback.
    fn start_speaker(&mut self) {
        if self.is_speaker_on() {
            return;
        }
        match A4Speaker::start(self.amplitude) {
            Ok(speaker) => {
                let info = speaker.info().clone();
                self.speaker = Some(speaker);
                self.log(format!(
                    "playing A4 on speakers '{}' ({} Hz)",
                    info.device_name, info.sample_rate
                ));
            }
            Err(error) => {
                self.log(format!("could not start speaker playback: {error}"));
            }
        }
    }

    /// Stops speaker playback.
    fn stop_speaker(&mut self) {
        if self.speaker.take().is_some() {
            self.log("stopped speaker playback".to_string());
        }
    }

    fn toggle_speaker(&mut self) {
        if self.is_speaker_on() {
            self.stop_speaker();
        } else {
            self.start_speaker();
        }
    }

    fn apply_amplitude(&mut self, value: f32) {
        self.amplitude = clamp_amplitude(value);
    }

    fn set_amplitude(&mut self, value: f32) {
        let clamped = clamp_amplitude(value);
        self.amplitude = clamped;
        self.log(format!("amplitude set to {:.2}", clamped));
    }

    fn status_text(&self) -> String {
        let mic_status = match &self.mic {
            Some(mic) => format!(
                "virtual mic '{}' loaded (sink module {}, source module {})",
                self.config.description,
                mic.sink_module_id(),
                mic.source_module_id()
            ),
            None => "virtual mic not loaded".to_string(),
        };
        let stream_status = if self.is_streaming() {
            "streaming A4"
        } else {
            "not streaming"
        };
        let listen_status = match &self.passthrough {
            Some(relay) => format!("listening in on microphone '{}'", relay.source_name()),
            None => "not listening in on a microphone".to_string(),
        };
        format!("{mic_status}; {stream_status}; {listen_status}")
    }

    /// Draws the whole window content into `ui` (called from `App::ui`).
    fn show(&mut self, ui: &mut egui::Ui) {
        self.refresh_status();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("A4 Virtual Microphone GUI");
            ui.label(egui::RichText::new(
                "Windowed egui control panel for `a4_virtual_mic` — creates a virtual \
                 PulseAudio/PipeWire microphone source delivering constant A4 (440 Hz) \
                 or a real microphone listened in on live.",
            ));
            ui.separator();

            ui.horizontal(|ui| {
                let mic_label = if self.is_mic_created() {
                    "Unload virtual mic"
                } else {
                    "Create virtual mic"
                };
                if ui.button(mic_label).clicked() {
                    self.toggle_virtual_mic();
                }

                let stream_label = if self.is_streaming() {
                    "Stop A4 stream"
                } else {
                    "Start A4 stream"
                };
                if ui.button(stream_label).clicked() {
                    self.toggle_streaming();
                }

                let speaker_label = if self.is_speaker_on() {
                    "Stop speakers"
                } else {
                    "Play to speakers"
                };
                if ui.button(speaker_label).clicked() {
                    self.toggle_speaker();
                }

                if ui.button("Refresh status").clicked() {
                    self.refresh_status();
                    self.log("refreshed system status".to_string());
                }
            });

            ui.add_space(4.0);
            ui.label(egui::RichText::new(self.status_text()).strong());

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let slider = ui.add(
                    egui::Slider::new(&mut self.amplitude, 0.0..=1.0)
                        .text("Tone amplitude (0.0..=1.0)"),
                );
                if slider.changed() {
                    let value = self.amplitude;
                    self.apply_amplitude(value);
                }
                if slider.drag_stopped() {
                    let value = self.amplitude;
                    self.set_amplitude(value);
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Listen in on microphone:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.mic_source_input)
                        .hint_text("source name (empty = server default)")
                        .desired_width(220.0),
                );
                let listen_label = if self.is_listening() {
                    "Stop listening"
                } else {
                    "Start listening"
                };
                if ui.button(listen_label).clicked() {
                    self.toggle_listening();
                }
            });
            ui.label(
                "Listening in relays that microphone's output into the virtual \
                 mic (replacing the A4 tone). Source names: `pactl list sources short`.",
            );

            ui.separator();
            ui.label(egui::RichText::new("System check:").strong());
            ui.horizontal(|ui| {
                ui.label(format!(
                    "pactl: {} | paplay: {} | server: {} | source present: {}",
                    if self.pactl_ok { "OK" } else { "MISSING" },
                    if self.paplay_ok { "OK" } else { "MISSING" },
                    if self.server_ok {
                        "reachable"
                    } else {
                        "not reachable"
                    },
                    if self.source_present { "yes" } else { "no" }
                ));
            });

            if !self.log.is_empty() {
                ui.separator();
                ui.label(egui::RichText::new("Events:").strong());
                for entry in &self.log {
                    ui.label(format!("- {entry}"));
                }
            }

            ui.add_space(8.0);
            ui.collapsing("Instructions & Usage", |ui| {
                ui.label(
                    "1. Click 'Create virtual mic' to load `module-null-sink` and \
                     `module-remap-source` into the sound server.\n\
                     2. Click 'Start A4 stream' to play a continuous 440 Hz sine wave into \
                     the virtual sink using `paplay`.\n\
                     3. Or listen in on a real microphone: type its source name from \
                     `pactl list sources short` (or leave the field empty for the \
                     server's default microphone) and click 'Start listening' — \
                     the virtual mic then carries that microphone's output \
                     instead of the tone (starting one feed stops the other).\n\
                     4. In any other recording app (or `microphone_gui`), select \
                     'A4 Virtual Microphone' as the input device — it will hear \
                     whatever feed is active!\n\
                     5. Use 'Play to speakers' for hardware testing without sound server modules \
                     (e.g. on Windows or headless environments).\n\
                     Note: On non-Unix platforms or without pactl/paplay, virtual mic creation \
                     reports clean errors rather than panicking.",
                );
            });
        });
    }
}

impl eframe::App for A4VirtualMicGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// Opens the egui window.
fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(540.0, 520.0)),
        ..Default::default()
    };
    eframe::run_native(
        "A4 Virtual Microphone GUI",
        options,
        Box::new(|_cc| Ok(Box::new(A4VirtualMicGuiApp::new()))),
    )
}

/// One-shot check mode (`--check`). Returns 0 if pactl and server are ok, 1 otherwise.
fn run_check() -> i32 {
    let pactl = pactl_available();
    let paplay = paplay_available();
    let server = pactl && server_reachable();
    println!("pactl:    {}", if pactl { "available" } else { "MISSING" });
    println!("paplay:   {}", if paplay { "available" } else { "MISSING" });
    println!(
        "server:   {}",
        if server { "reachable" } else { "NOT reachable" }
    );
    if server {
        let present = virtual_source_present(&VirtualMicConfig::default().source_name);
        println!(
            "virtual source: {}",
            if present { "present" } else { "not loaded" }
        );
    }
    if pactl && server {
        0
    } else {
        1
    }
}

fn usage() -> &'static str {
    "Usage:\n\
     \x20 a4_virtual_mic_gui           egui window (default)\n\
     \x20 a4_virtual_mic_gui --check   print server/pactl status once; exit 1 if missing\n\
     \x20 a4_virtual_mic_gui --help    show this help"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            if let Err(error) = run_gui() {
                eprintln!("could not run the A4 virtual microphone GUI: {error}");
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

    #[test]
    fn clamp_amplitude_bounds_and_sanitizes() {
        assert_eq!(clamp_amplitude(0.5), 0.5);
        assert_eq!(clamp_amplitude(2.0), 1.0);
        assert_eq!(clamp_amplitude(-1.0), 0.0);
        assert_eq!(clamp_amplitude(f32::NAN), DEFAULT_AMPLITUDE);
    }

    #[test]
    fn empty_app_reports_not_created_and_not_streaming() {
        let app = A4VirtualMicGuiApp::empty();
        assert!(!app.is_mic_created());
        assert!(!app.is_streaming());
        assert!(!app.is_listening());
        assert!(!app.is_speaker_on());
        assert_eq!(app.amplitude, DEFAULT_AMPLITUDE);
    }

    #[test]
    fn requested_mic_source_blank_means_the_server_default() {
        assert_eq!(requested_mic_source(""), None);
        assert_eq!(requested_mic_source("   "), None);
        assert_eq!(requested_mic_source(" usb_mic "), Some("usb_mic"));
    }

    #[test]
    fn apply_and_set_amplitude_work_correctly() {
        let mut app = A4VirtualMicGuiApp::empty();
        app.apply_amplitude(0.8);
        assert_eq!(app.amplitude, 0.8);
        assert!(app.log.is_empty());

        app.set_amplitude(1.5);
        assert_eq!(app.amplitude, 1.0);
        assert!(!app.log.is_empty());
    }

    #[test]
    fn status_text_reflects_states() {
        let app = A4VirtualMicGuiApp::empty();
        let status = app.status_text();
        assert!(status.contains("virtual mic not loaded"));
        assert!(status.contains("not streaming"));
        assert!(status.contains("not listening in on a microphone"));
    }
}
