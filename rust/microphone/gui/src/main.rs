//! `microphone_gui` — an egui GUI built on the `microphone` library.
//!
//! This is the windowed counterpart of the terminal UI in `../ui/`
//! (`microphone_ui`): it lists the system's microphone/input devices,
//! shows which one is the default, lets the user switch listening to
//! any of the other devices with a per-device Listen button, and —
//! while listening — shows a live peak/RMS meter, a level-history graph
//! and a speech-vs-quiet indicator, all driven by the library's device
//! enumeration (`list_input_devices`, `default_input_device`), capture
//! (`MicrophoneCapture`) and level detection (`LevelDetector`) APIs.
//! Optionally, the captured audio can also be played back live through
//! the default speakers (`SpeakerPlayback`) from a checkbox + volume
//! slider. The terminal UI is a separate crate and is not modified by
//! this one; both front ends sit on the same shared library.
//!
//! ```sh
//! cargo run -p microphone_gui              # egui window (from rust/microphone)
//! cargo run -p microphone_gui -- --check   # print devices once; exit 1 if none
//! ```
//!
//! On a machine without a microphone the window still opens and shows
//! that state (plus how to check for one) instead of failing. Unlike the
//! terminal UI it needs a display and the extra system libraries eframe's
//! native backend links against (see `README.MD` in this directory);
//! `--check`/`--help` need neither.
//!
//! The screen state (`MicGuiApp`) and the pure helpers (threshold
//! clamping, history-graph points) are kept separate from egui drawing
//! and are covered by unit tests that need no display or audio hardware,
//! mirroring the terminal UI's `MicUi` split.

use eframe::egui;
use microphone::{
    default_input_device, default_output_device, list_input_devices, AudioLevel, CaptureInfo,
    InputDeviceInfo, LevelDetector, MicrophoneCapture, PlaybackInfo, SpeakerPlayback,
    DEFAULT_PLAYBACK_VOLUME, DEFAULT_THRESHOLD_RMS,
};
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

/// Silent chunks a `LevelDetector` hangover bridges before reporting quiet.
const HANGOVER_FRAMES: usize = 3;
/// How many recent events the window keeps in its event log.
const MAX_LOG_LINES: usize = 6;
/// How many recent chunk levels the history graph keeps.
const MAX_HISTORY_POINTS: usize = 120;
/// Height, in points, of the level-history graph.
const HISTORY_HEIGHT: f32 = 90.0;
/// How often the window repaints while listening (the terminal UI redraws
/// on the same cadence).
const REPAINT_DELAY: Duration = Duration::from_millis(50);
/// Step applied to the speech threshold by the `+`/`-` buttons.
const THRESHOLD_STEP: f32 = 0.005;

/// Clamps a speech threshold to the usable `0.0..=1.0` range, falling back
/// to [`DEFAULT_THRESHOLD_RMS`] for a non-finite value.
fn clamp_threshold(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        DEFAULT_THRESHOLD_RMS
    }
}

/// The threshold `current + delta`, clamped to `0.0..=1.0`.
fn adjust_threshold(current: f32, delta: f32) -> f32 {
    clamp_threshold(current + delta)
}

/// Clamps a measured level for display: finite values to `0.0..=1.0`
/// (full scale is `1.0`), anything else to silence.
fn clamp_level(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Clamps a playback volume to `0.0..=1.0`, falling back to
/// [`DEFAULT_PLAYBACK_VOLUME`] for a non-finite value.
fn clamp_playback_volume(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        DEFAULT_PLAYBACK_VOLUME
    }
}

/// The default microphone's name to display for an enumerated device
/// list: the device the backend flagged as default, else `fallback`
/// when it names one of the listed devices. An empty list has no
/// default, whatever the backend reports on its own. (Same rule as the
/// terminal UI, whose state types are private to that binary crate.)
fn resolve_default_name(devices: &[InputDeviceInfo], fallback: Option<String>) -> Option<String> {
    let flagged = devices
        .iter()
        .find(|device| device.is_default)
        .map(|device| device.name.clone());
    flagged.or_else(|| fallback.filter(|name| devices.iter().any(|device| &device.name == name)))
}

/// Appends one level to a history series, keeping only the most recent
/// [`MAX_HISTORY_POINTS`] values (each clamped for display).
fn push_history(history: &mut Vec<f32>, value: f32) {
    history.push(clamp_level(value));
    let excess = history.len().saturating_sub(MAX_HISTORY_POINTS);
    if excess > 0 {
        history.drain(..excess);
    }
}

/// Maps a history series to graph points inside `rect`: the oldest value
/// at the left, the newest at the right, `0.0` along the bottom and
/// `1.0` (full scale) along the top. A single value sits at the left.
fn history_points(rect: egui::Rect, values: &[f32]) -> Vec<egui::Pos2> {
    if values.is_empty() {
        return Vec::new();
    }
    let last = values.len().saturating_sub(1);
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let fraction = if last == 0 {
                0.0
            } else {
                index as f32 / last as f32
            };
            egui::pos2(
                rect.left() + fraction * rect.width(),
                rect.bottom() - clamp_level(*value) * rect.height(),
            )
        })
        .collect()
}

/// State behind the microphone GUI window.
///
/// Holds the enumerated devices, the optional live capture stream, the
/// speech detector and the most recent level, the level history drawn by
/// the graph, plus a short event log. Chunk processing
/// (`process_chunk`, `poll_capture`) does not touch egui, which keeps it
/// unit-testable without audio hardware; `eframe::App::ui` only draws
/// this state and forwards button/slider events to it.
struct MicGuiApp {
    devices: Vec<InputDeviceInfo>,
    default_name: Option<String>,
    /// Backend id of the device listening, if any (see `listen_on`).
    selected_device_id: Option<String>,
    capture: Option<MicrophoneCapture>,
    /// Live speaker playback stream, if playing back what the capture
    /// delivers (see `set_playback_enabled`).
    playback: Option<SpeakerPlayback>,
    /// Whether speaker playback is wanted. Persists across capture
    /// stop/start and device switches (playback then restarts at the new
    /// capture's sample rate); the stream itself lives in `playback`.
    playback_enabled: bool,
    /// Desired playback volume (`0.0..=1.0`); applied to `playback` live.
    playback_volume: f32,
    detector: LevelDetector,
    threshold: f32,
    level: Option<AudioLevel>,
    chunks_received: u64,
    samples_received: u64,
    peak_history: Vec<f32>,
    rms_history: Vec<f32>,
    log: Vec<String>,
}

impl MicGuiApp {
    /// An app with no devices enumerated and no capture started.
    fn empty() -> Self {
        MicGuiApp {
            devices: Vec::new(),
            default_name: None,
            selected_device_id: None,
            capture: None,
            playback: None,
            playback_enabled: false,
            playback_volume: DEFAULT_PLAYBACK_VOLUME,
            detector: LevelDetector::with_hangover(DEFAULT_THRESHOLD_RMS, HANGOVER_FRAMES),
            threshold: DEFAULT_THRESHOLD_RMS,
            level: None,
            chunks_received: 0,
            samples_received: 0,
            peak_history: Vec::new(),
            rms_history: Vec::new(),
            log: Vec::new(),
        }
    }

    /// Enumerates the system's input devices and, if one is present,
    /// starts listening right away so the meter is live.
    fn new() -> Self {
        let mut app = MicGuiApp::empty();
        app.refresh_devices();
        if let Some(default) = app.devices.iter().find(|device| device.is_default) {
            app.selected_device_id = Some(default.id.clone());
        }
        if !app.devices.is_empty() {
            app.start_listening();
        }
        app
    }

    fn device_count(&self) -> usize {
        self.devices.len()
    }

    fn is_listening(&self) -> bool {
        self.capture.is_some()
    }

    fn capture_info(&self) -> Option<&CaptureInfo> {
        self.capture.as_ref().map(MicrophoneCapture::info)
    }

    /// Backend id of the device last chosen for listening (see
    /// `listen_on`); `None` until a device is picked or listening starts
    /// on the default device.
    fn selected_device_id(&self) -> Option<&str> {
        self.selected_device_id.as_deref()
    }

    /// Whether a speaker playback stream is currently playing.
    fn is_playback_on(&self) -> bool {
        self.playback.is_some()
    }

    /// Whether speaker playback is wanted (the checkbox), whether or not
    /// a stream is currently open (it opens when capture starts).
    fn playback_enabled(&self) -> bool {
        self.playback_enabled
    }

    fn playback_volume(&self) -> f32 {
        self.playback_volume
    }

    fn playback_info(&self) -> Option<&PlaybackInfo> {
        self.playback.as_ref().map(SpeakerPlayback::info)
    }

    fn threshold_rms(&self) -> f32 {
        self.detector.threshold_rms()
    }

    fn level(&self) -> Option<AudioLevel> {
        self.level
    }

    fn chunks_received(&self) -> u64 {
        self.chunks_received
    }

    fn samples_received(&self) -> u64 {
        self.samples_received
    }

    /// One-line status: listening (with capture details), no microphone,
    /// or not listening yet.
    fn status_text(&self) -> String {
        let base = match self.capture_info() {
            Some(info) => format!(
                "listening on '{}' ({} Hz, {} channel(s), {})",
                info.device_name, info.sample_rate, info.channels, info.sample_format
            ),
            None if self.devices.is_empty() => {
                "no microphone available — press Refresh after connecting one".to_string()
            }
            None => "not listening — press Start listening".to_string(),
        };
        match (self.playback_info(), self.playback_enabled()) {
            (Some(info), _) => format!(
                "{base}; playing back through speakers '{}' ({} Hz, {} channel(s), {})",
                info.device_name, info.sample_rate, info.channels, info.sample_format
            ),
            (None, true) => {
                format!("{base}; speaker playback on — start listening to hear the microphone")
            }
            (None, false) => base,
        }
    }

    /// `SPEECH`/`quiet` for the latest level, or `--` before any chunk.
    fn speech_text(&self) -> &'static str {
        match self.level {
            Some(level) if level.speech_active => "SPEECH",
            Some(_) => "quiet",
            None => "--",
        }
    }

    fn log(&mut self, message: String) {
        self.log.push(message);
        let excess = self.log.len().saturating_sub(MAX_LOG_LINES);
        if excess > 0 {
            self.log.drain(..excess);
        }
    }

    /// Re-enumerates the system's input devices. Does not start or stop
    /// capture; the Start/Stop button controls that.
    fn refresh_devices(&mut self) {
        match list_input_devices() {
            Ok(devices) => {
                let count = devices.len();
                let fallback = default_input_device().ok().map(|device| device.name);
                self.default_name = resolve_default_name(&devices, fallback);
                self.devices = devices;
                self.log(format!("{count} input device(s) found"));
            }
            Err(error) => {
                self.devices.clear();
                self.default_name = None;
                self.log(format!("could not list input devices: {error}"));
            }
        }
    }

    /// Starts capturing from the default microphone, if not already.
    fn start_listening(&mut self) {
        if self.is_listening() {
            return;
        }
        self.begin_capture(MicrophoneCapture::start());
    }

    /// Switches listening to the device with backend id `device_id`
    /// (the per-device "Listen" button in the device list), stopping any
    /// capture from another device first.
    fn listen_on(&mut self, device_id: &str) {
        self.stop_listening();
        self.selected_device_id = Some(device_id.to_string());
        self.begin_capture(MicrophoneCapture::start_from_id(device_id));
    }

    /// Installs a just-started capture stream (or logs why it failed) and
    /// clears the previous level and graph. Shared by `start_listening`
    /// and `listen_on`.
    fn begin_capture(&mut self, result: Result<MicrophoneCapture, microphone::MicrophoneError>) {
        match result {
            Ok(capture) => {
                let info = capture.info().clone();
                self.capture = Some(capture);
                self.detector.reset();
                self.level = None;
                self.peak_history.clear();
                self.rms_history.clear();
                self.log(format!(
                    "listening on '{}' ({} Hz, {} channel(s), {})",
                    info.device_name, info.sample_rate, info.channels, info.sample_format
                ));
                if self.playback_enabled() {
                    self.start_playback_for_capture();
                }
            }
            Err(error) => {
                self.log(format!("could not start listening: {error}"));
            }
        }
    }

    /// Stops capturing, if listening, and stops any speaker playback with
    /// it (the desired playback on/off state is kept: starting listening
    /// again resumes playback). The last level and graph stay visible
    /// until the next start.
    fn stop_listening(&mut self) {
        if let Some(capture) = self.capture.take() {
            let name = capture.info().device_name.clone();
            self.log(format!("stopped listening on '{name}'"));
        }
        if self.stop_playback_stream() {
            self.log("speaker playback stopped".to_string());
        }
    }

    /// Toggles listening (the Start/Stop button).
    fn toggle_listening(&mut self) {
        if self.is_listening() {
            self.stop_listening();
        } else {
            self.start_listening();
        }
    }

    /// Turns speaker playback on/off (the checkbox). Turning it on while
    /// listening opens the playback stream at the capture's sample rate;
    /// turning it on while not listening just records the desired state
    /// (capture start opens the stream then), so the status line says to
    /// start listening. Turning it off stops the stream but keeps the
    /// volume setting. A hardware failure to open the output device is
    /// logged and leaves the desired state on, so switching device or
    /// restarting listening retries it.
    fn set_playback_enabled(&mut self, enabled: bool) {
        self.playback_enabled = enabled;
        if enabled {
            if self.is_playback_on() {
                return;
            }
            if self.is_listening() {
                self.start_playback_for_capture();
            } else {
                self.log(
                    "speaker playback on — start listening to hear the microphone".to_string(),
                );
            }
        } else {
            self.stop_playback_stream();
            self.log("speaker playback off".to_string());
        }
    }

    /// Drops the playback stream, if any; returns whether one was open.
    /// Does not touch the desired on/off state or the volume.
    fn stop_playback_stream(&mut self) -> bool {
        self.playback.take().is_some()
    }

    /// (Re)opens speaker playback for the current capture, at the
    /// capture's sample rate and the current volume, replacing any
    /// existing stream (its input rate may no longer match after a
    /// device switch). Logs why it failed instead of panicking — no
    /// output device is a normal headless state.
    fn start_playback_for_capture(&mut self) {
        self.stop_playback_stream();
        let Some(info) = self.capture_info().cloned() else {
            return;
        };
        match SpeakerPlayback::start(info.sample_rate) {
            Ok(playback) => {
                let playback_info = playback.info().clone();
                playback.set_volume(self.playback_volume());
                self.playback = Some(playback);
                self.log(format!(
                    "playing back through speakers '{}' ({} Hz, {} channel(s), {})",
                    playback_info.device_name,
                    playback_info.sample_rate,
                    playback_info.channels,
                    playback_info.sample_format
                ));
            }
            Err(error) => {
                self.log(format!("could not start speaker playback: {error}"));
            }
        }
    }

    /// Applies a playback volume to the stored setting and any live
    /// stream, without logging (the slider calls this while dragging).
    fn apply_playback_volume(&mut self, value: f32) {
        let clamped = clamp_playback_volume(value);
        self.playback_volume = clamped;
        if let Some(playback) = &self.playback {
            playback.set_volume(clamped);
        }
    }

    /// Sets the playback volume, clamped to `0.0..=1.0`, and logs it.
    fn set_playback_volume(&mut self, value: f32) {
        self.apply_playback_volume(value);
        self.log(format!(
            "playback volume set to {:.3}",
            self.playback_volume()
        ));
    }

    /// Applies a threshold to the detector and the slider field without
    /// logging (the slider calls this continuously while dragging).
    fn apply_threshold(&mut self, value: f32) {
        let clamped = clamp_threshold(value);
        self.threshold = clamped;
        self.detector = LevelDetector::with_hangover(clamped, HANGOVER_FRAMES);
    }

    /// Sets the speech RMS threshold, clamped to `0.0..=1.0`, and logs it
    /// (the `+`/`-` buttons go through here).
    fn set_threshold(&mut self, value: f32) {
        self.apply_threshold(value);
        self.log(format!("speech threshold set to {:.3}", self.threshold));
    }

    /// Raises (`delta > 0`, the `+` button) or lowers the threshold.
    fn adjust_threshold_by(&mut self, delta: f32) {
        let adjusted = adjust_threshold(self.detector.threshold_rms(), delta);
        self.set_threshold(adjusted);
    }

    /// Measures one captured chunk, updates the displayed level and the
    /// history graph, and — if speaker playback is on — queues the same
    /// chunk for playback through the default speakers.
    fn process_chunk(&mut self, samples: &[f32]) {
        self.chunks_received += 1;
        self.samples_received += samples.len() as u64;
        let level = self.detector.update(samples);
        push_history(&mut self.peak_history, level.peak);
        push_history(&mut self.rms_history, level.rms);
        self.level = Some(level);
        if let Some(playback) = &self.playback {
            playback.push_chunk(samples);
        }
    }

    /// Drains every chunk that has arrived since the last call (without
    /// blocking) and folds them into the displayed level.
    fn poll_capture(&mut self) {
        let mut chunks = Vec::new();
        let mut disconnected = false;
        if let Some(capture) = &self.capture {
            loop {
                match capture.try_recv() {
                    Ok(chunk) => chunks.push(chunk),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        for chunk in &chunks {
            self.process_chunk(chunk);
        }
        if disconnected {
            self.capture = None;
            if self.stop_playback_stream() {
                self.log("speaker playback stopped".to_string());
            }
            self.log("capture stream ended (device removed?)".to_string());
        }
    }

    /// Draws the level-history graph: peak and RMS series plus a line at
    /// the current speech threshold.
    fn draw_history(&self, ui: &mut egui::Ui) {
        let (rect, _response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), HISTORY_HEIGHT),
            egui::Sense::hover(),
        );
        let painter = ui.painter_at(rect);
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(4),
            ui.visuals().faint_bg_color,
        );
        let threshold_y = rect.bottom() - clamp_level(self.threshold_rms()) * rect.height();
        painter.line_segment(
            [
                egui::pos2(rect.left(), threshold_y),
                egui::pos2(rect.right(), threshold_y),
            ],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(200, 80, 80)),
        );
        for (history, color) in [
            (&self.peak_history, egui::Color32::LIGHT_BLUE),
            (&self.rms_history, egui::Color32::from_rgb(230, 180, 60)),
        ] {
            let points = history_points(rect, history);
            for pair in points.windows(2) {
                painter.line_segment([pair[0], pair[1]], egui::Stroke::new(1.5, color));
            }
        }
    }

    /// Draws the whole window content into `ui` (called from `App::ui`).
    fn show(&mut self, ui: &mut egui::Ui) {
        self.poll_capture();
        if self.is_listening() {
            ui.ctx().request_repaint_after(REPAINT_DELAY);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Microphone GUI");
            ui.label(egui::RichText::new(
                "Windowed (egui) front end for the microphone library — \
                 the terminal UI (`microphone_ui`) is unchanged.",
            ));
            ui.separator();

            ui.horizontal(|ui| {
                let listen_label = if self.is_listening() {
                    "Stop listening"
                } else {
                    "Start listening"
                };
                if ui.button(listen_label).clicked() {
                    self.toggle_listening();
                }
                if ui.button("Refresh devices").clicked() {
                    self.refresh_devices();
                }
            });
            ui.label(egui::RichText::new(self.status_text()).strong());

            ui.horizontal(|ui| {
                let mut enabled = self.playback_enabled();
                if ui
                    .checkbox(
                        &mut enabled,
                        "Play microphone input back through the default speakers",
                    )
                    .changed()
                {
                    self.set_playback_enabled(enabled);
                }
            });
            ui.horizontal(|ui| {
                let slider = ui.add(
                    egui::Slider::new(&mut self.playback_volume, 0.0..=1.0).text("Playback volume"),
                );
                if slider.changed() {
                    let value = self.playback_volume;
                    self.apply_playback_volume(value);
                }
                if slider.drag_stopped() {
                    let value = self.playback_volume;
                    self.set_playback_volume(value);
                }
            });
            if self.playback_enabled() {
                ui.weak(
                    "Use headphones for live monitoring — microphone audio played \
                     through nearby speakers can feedback (howl) loudly.",
                );
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let slider = ui.add(
                    egui::Slider::new(&mut self.threshold, 0.0..=1.0)
                        .text("Speech threshold (RMS)"),
                );
                let changed = slider.changed();
                let stopped = slider.drag_stopped();
                if changed {
                    let value = self.threshold;
                    self.apply_threshold(value);
                }
                if stopped {
                    self.log(format!("speech threshold set to {:.3}", self.threshold));
                }
                if ui.button("-").clicked() {
                    self.adjust_threshold_by(-THRESHOLD_STEP);
                }
                if ui.button("+").clicked() {
                    self.adjust_threshold_by(THRESHOLD_STEP);
                }
            });

            ui.add_space(4.0);
            let (peak, rms, speech) = match self.level() {
                Some(level) => (level.peak, level.rms, Some(level.speech_active)),
                None => (0.0, 0.0, None),
            };
            ui.horizontal(|ui| {
                ui.label("Peak");
                ui.add(
                    egui::ProgressBar::new(clamp_level(peak))
                        .text(format!("{:.3}", clamp_level(peak))),
                );
            });
            ui.horizontal(|ui| {
                ui.label("RMS");
                ui.add(
                    egui::ProgressBar::new(clamp_level(rms))
                        .fill(egui::Color32::from_rgb(230, 180, 60))
                        .text(format!("{:.3}", clamp_level(rms))),
                );
            });
            let speech_color = match speech {
                Some(true) => egui::Color32::GREEN,
                Some(false) => egui::Color32::GRAY,
                None => egui::Color32::GRAY,
            };
            ui.horizontal(|ui| {
                ui.label("Speech:");
                ui.label(
                    egui::RichText::new(self.speech_text())
                        .strong()
                        .color(speech_color),
                );
            });

            ui.add_space(4.0);
            ui.label("Level history (peak in blue, RMS in amber, threshold in red):");
            if self.peak_history.is_empty() {
                ui.weak("No audio yet — start listening in a room with sound.");
            }
            self.draw_history(ui);

            ui.add_space(4.0);
            ui.label(format!(
                "Chunks received: {} ({} samples)",
                self.chunks_received(),
                self.samples_received()
            ));

            ui.separator();
            ui.label(egui::RichText::new(format!("Devices ({}):", self.device_count())).strong());
            // `listen_request` is assigned inside the scroll-area closure
            // and acted on after it, once this borrow of `self.devices`
            // ends and `listen_on` can take `&mut self`.
            let mut listen_request: Option<String> = None;
            egui::ScrollArea::new([false, true]).show(ui, |ui| {
                if self.devices.is_empty() {
                    ui.label("(none found)");
                    ui.weak(
                        "Check a microphone is connected/enabled and a sound \
                         server is running (e.g. `pactl list sources`), then \
                         press Refresh devices.",
                    );
                } else {
                    for device in &self.devices {
                        ui.horizontal(|ui| {
                            let name = if device.is_default {
                                format!("{} (default)", device.name)
                            } else {
                                device.name.clone()
                            };
                            ui.label(egui::RichText::new(name).strong());
                            let active = self.is_listening()
                                && self.selected_device_id() == Some(device.id.as_str());
                            let button_label = if active { "Listening…" } else { "Listen" };
                            if ui.button(button_label).clicked() && !active {
                                listen_request = Some(device.id.clone());
                            }
                        });
                        if !device.id.is_empty() {
                            ui.monospace(format!("id: {}", device.id));
                        }
                    }
                }
            });
            if let Some(device_id) = listen_request {
                self.listen_on(&device_id);
            }
            ui.label(format!(
                "Default microphone: {}",
                self.default_name.as_deref().unwrap_or("none")
            ));

            if !self.log.is_empty() {
                ui.separator();
                ui.label(egui::RichText::new("Events:").strong());
                for entry in &self.log {
                    ui.label(format!("- {entry}"));
                }
            }

            ui.collapsing("Help", |ui| {
                ui.label(
                    "The bars and graph show the peak and RMS level of the \
                     audio arriving from the selected microphone right now \
                     (1.000 is full scale). SPEECH means the RMS level \
                     reached the threshold; raise it in a noisy room, lower \
                     it for a quiet or distant microphone. Start/Stop \
                     listening toggles capture on the default microphone; \
                     Refresh devices re-enumerates the system's input \
                     devices; press Listen next to a device in the list \
                      below to switch listening to it. The \
                      'Play microphone input back through the default \
                      speakers' checkbox plays whatever the selected \
                      microphone hears straight back out of the default \
                      speakers (resampled to that device's rate) at the \
                      Playback volume — use headphones, or the mic will \
                      pick its own playback up and howl. Playback follows \
                      listening: it starts with capture, stops with it, \
                      and restarts at a new device's rate when you switch \
                      devices.",
                );
            });
        });
    }
}

impl eframe::App for MicGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// Opens the egui window. Returns `Err` only if the native window/event
/// loop cannot be created (e.g. no display); a missing microphone is a
/// state shown inside the window, not an error.
fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(560.0, 640.0)),
        ..Default::default()
    };
    eframe::run_native(
        "Microphone GUI",
        options,
        Box::new(|_creation_context| Ok(Box::new(MicGuiApp::new()))),
    )
}

/// One-shot, non-interactive device report (the `--check` mode). Returns
/// the process exit code: `0` when a microphone is present, `1` otherwise,
/// mirroring the library demo binary and the terminal UI. The default
/// speaker (where playback would go) is printed too, but does not affect
/// the exit code — playback is optional.
fn run_check() -> i32 {
    match list_input_devices() {
        Ok(devices) if !devices.is_empty() => {
            println!("{} input device(s) found:", devices.len());
            for device in &devices {
                let marker = if device.is_default { " (default)" } else { "" };
                println!("  - {}{marker}", device.name);
                if !device.id.is_empty() {
                    println!("      id: {}", device.id);
                }
            }
            match default_input_device() {
                Ok(default) => println!("Default microphone: {}", default.name),
                Err(error) => println!("Default microphone: none ({error})"),
            }
            match default_output_device() {
                Ok(default) => println!("Default speaker: {}", default.name),
                Err(error) => println!("Default speaker: none ({error})"),
            }
            0
        }
        Ok(_) => {
            println!("No microphone/input devices found on this system.");
            println!(
                "On Ubuntu, check the mic is connected/enabled and that \
                 PipeWire or PulseAudio is running (`pactl list sources`)."
            );
            match default_output_device() {
                Ok(default) => println!("Default speaker: {}", default.name),
                Err(error) => println!("Default speaker: none ({error})"),
            }
            1
        }
        Err(error) => {
            eprintln!("Could not list input devices: {error}");
            1
        }
    }
}

fn usage() -> &'static str {
    "Usage:\n\
     \x20 microphone_gui            egui window (default)\n\
     \x20 microphone_gui --check    print input devices and the default speaker once; exit 1 if no microphone found\n\
     \x20 microphone_gui --help     show this help"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            if let Err(error) = run_gui() {
                eprintln!("could not run the microphone GUI: {error}");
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

    fn sine_wave(amplitude: f32, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|i| amplitude * (2.0 * std::f32::consts::PI * i as f32 / samples as f32).sin())
            .collect()
    }

    fn device(name: &str, is_default: bool) -> InputDeviceInfo {
        InputDeviceInfo {
            name: name.to_string(),
            id: String::new(),
            is_default,
        }
    }

    #[test]
    fn clamp_and_adjust_threshold_clamp_to_unit_range() {
        assert!((adjust_threshold(DEFAULT_THRESHOLD_RMS, THRESHOLD_STEP) - 0.015).abs() < 1e-6);
        assert_eq!(adjust_threshold(0.999, 1.0), 1.0);
        assert_eq!(adjust_threshold(0.0, -1.0), 0.0);
        assert_eq!(clamp_threshold(f32::NAN), DEFAULT_THRESHOLD_RMS);
        assert_eq!(clamp_threshold(f32::INFINITY), DEFAULT_THRESHOLD_RMS);
        assert_eq!(clamp_level(f32::NAN), 0.0);
        assert_eq!(clamp_level(2.0), 1.0);
        assert_eq!(clamp_level(-1.0), 0.0);
    }

    #[test]
    fn resolve_default_name_prefers_flagged_then_matching_fallback() {
        let devices = vec![device("USB Mic", false), device("Built-in Mic", true)];
        assert_eq!(
            resolve_default_name(&devices, Some("USB Mic".to_string())),
            Some("Built-in Mic".to_string())
        );

        let unflagged = vec![device("USB Mic", false), device("Built-in Mic", false)];
        assert_eq!(
            resolve_default_name(&unflagged, Some("USB Mic".to_string())),
            Some("USB Mic".to_string())
        );
        assert_eq!(
            resolve_default_name(&unflagged, Some("Not Listed".to_string())),
            None
        );
        assert_eq!(resolve_default_name(&unflagged, None), None);
        assert_eq!(
            resolve_default_name(&[], Some("Default Audio Device".to_string())),
            None
        );
    }

    #[test]
    fn history_points_map_values_into_the_rect() {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 50.0));
        assert!(history_points(rect, &[]).is_empty());

        let single = history_points(rect, &[0.5]);
        assert_eq!(single.len(), 1);
        assert!((single[0].x - 10.0).abs() < 1e-6);
        assert!((single[0].y - 45.0).abs() < 1e-6);

        let points = history_points(rect, &[0.0, 1.0, 2.0, f32::NAN, -1.0]);
        assert_eq!(points.len(), 5);
        assert!((points[0].y - 70.0).abs() < 1e-6, "silence at the bottom");
        assert!((points[1].y - 20.0).abs() < 1e-6, "full scale at the top");
        assert!((points[2].y - 20.0).abs() < 1e-6, "over-full-scale clamps");
        assert!((points[3].y - 70.0).abs() < 1e-6, "NaN draws as silence");
        assert!((points[4].x - 110.0).abs() < 1e-6, "newest at the right");
    }

    #[test]
    fn push_history_clamps_and_caps_the_series() {
        let mut history = Vec::new();
        push_history(&mut history, 2.0);
        assert_eq!(history, vec![1.0]);
        for _ in 0..MAX_HISTORY_POINTS {
            push_history(&mut history, 0.25);
        }
        assert_eq!(history.len(), MAX_HISTORY_POINTS);
        assert!(history.iter().all(|value| *value == 0.25));
    }

    #[test]
    fn empty_app_reports_no_microphone_and_no_speech() {
        let app = MicGuiApp::empty();
        assert_eq!(app.device_count(), 0);
        assert!(!app.is_listening());
        assert!(app.status_text().contains("no microphone available"));
        assert_eq!(app.speech_text(), "--");
        assert_eq!(app.level(), None);
        assert_eq!(app.threshold_rms(), DEFAULT_THRESHOLD_RMS);
    }

    #[test]
    fn app_with_devices_reports_not_listening_status() {
        let mut app = MicGuiApp::empty();
        app.devices = vec![device("USB Mic", true)];
        app.default_name = Some("USB Mic".to_string());
        assert_eq!(app.device_count(), 1);
        assert!(app.status_text().contains("not listening"));
    }

    #[test]
    fn listen_on_records_selection_and_fails_cleanly_without_the_device() {
        let mut app = MicGuiApp::empty();
        assert_eq!(app.selected_device_id(), None);

        // No real device carries this id, so switching to it must log the
        // failure (never panic) and leave the app not listening, but the
        // choice is remembered for the device list's active highlight.
        app.listen_on("__no_such_device__");
        assert_eq!(app.selected_device_id(), Some("__no_such_device__"));
        assert!(!app.is_listening());
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("could not start listening")));
    }

    #[test]
    fn process_chunk_updates_level_counters_history_and_speech() {
        let mut app = MicGuiApp::empty();
        app.process_chunk(&sine_wave(0.5, 512));
        let level = app.level().expect("level after a chunk");
        assert!(level.peak > 0.49);
        assert!(level.speech_active);
        assert_eq!(app.speech_text(), "SPEECH");
        assert_eq!(app.chunks_received(), 1);
        assert_eq!(app.samples_received(), 512);
        assert_eq!(app.peak_history.len(), 1);
        assert_eq!(app.rms_history.len(), 1);

        // One silent chunk is bridged by the detector hangover.
        app.process_chunk(&[0.0; 64]);
        let level = app.level().expect("level after silence");
        assert_eq!(level.peak, 0.0);
        assert!(level.speech_active);
        assert_eq!(app.chunks_received(), 2);
        assert_eq!(app.peak_history.len(), 2);
    }

    #[test]
    fn set_threshold_clamps_syncs_slider_field_and_logs() {
        let mut app = MicGuiApp::empty();
        app.set_threshold(5.0);
        assert_eq!(app.threshold_rms(), 1.0);
        assert_eq!(app.threshold, 1.0);
        app.set_threshold(-1.0);
        assert_eq!(app.threshold_rms(), 0.0);
        app.adjust_threshold_by(THRESHOLD_STEP);
        assert!((app.threshold_rms() - THRESHOLD_STEP).abs() < 1e-6);
        assert_eq!(app.threshold, app.threshold_rms());
    }

    #[test]
    fn apply_threshold_updates_detector_without_logging() {
        let mut app = MicGuiApp::empty();
        app.apply_threshold(0.25);
        assert_eq!(app.threshold_rms(), 0.25);
        assert_eq!(app.threshold, 0.25);
        assert!(app.log.is_empty());
    }

    #[test]
    fn stop_and_poll_without_capture_are_noops() {
        let mut app = MicGuiApp::empty();
        app.stop_listening();
        app.poll_capture();
        assert!(!app.is_listening());
        assert_eq!(app.capture_info(), None);
        assert_eq!(app.chunks_received(), 0);
    }

    #[test]
    fn clamp_playback_volume_clamps_to_unit_range() {
        assert_eq!(clamp_playback_volume(0.25), 0.25);
        assert_eq!(clamp_playback_volume(5.0), 1.0);
        assert_eq!(clamp_playback_volume(-1.0), 0.0);
        assert_eq!(clamp_playback_volume(f32::NAN), DEFAULT_PLAYBACK_VOLUME);
    }

    #[test]
    fn playback_is_off_and_at_default_volume_by_default() {
        let app = MicGuiApp::empty();
        assert!(!app.playback_enabled());
        assert!(!app.is_playback_on());
        assert_eq!(app.playback_info(), None);
        assert_eq!(app.playback_volume(), DEFAULT_PLAYBACK_VOLUME);
        assert!(!app.status_text().contains("speaker playback"));
    }

    #[test]
    fn enabling_playback_without_capture_records_desired_state_only() {
        let mut app = MicGuiApp::empty();
        app.set_playback_enabled(true);
        // No capture is running, so no stream can open yet — on any
        // machine. The desired state is remembered for capture start.
        assert!(app.playback_enabled());
        assert!(!app.is_playback_on());
        assert!(app.status_text().contains("speaker playback on"));
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("speaker playback on")));

        app.set_playback_enabled(false);
        assert!(!app.playback_enabled());
        assert!(!app.is_playback_on());
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("speaker playback off")));
    }

    #[test]
    fn set_playback_volume_clamps_syncs_field_and_logs() {
        let mut app = MicGuiApp::empty();
        app.set_playback_volume(5.0);
        assert_eq!(app.playback_volume(), 1.0);
        app.set_playback_volume(-1.0);
        assert_eq!(app.playback_volume(), 0.0);
        app.apply_playback_volume(0.25);
        assert_eq!(app.playback_volume(), 0.25);
        // apply_* (the dragging path) must not spam the log.
        let logged = app.log.len();
        app.apply_playback_volume(0.5);
        assert_eq!(app.log.len(), logged);
    }

    #[test]
    fn process_chunk_with_playback_wanted_but_no_stream_still_measures() {
        // Playback wanted but no capture/stream yet: chunks fed in
        // directly are measured as usual and forwarding is a no-op
        // (never a panic), whatever the host's audio hardware.
        let mut app = MicGuiApp::empty();
        app.set_playback_enabled(true);
        app.process_chunk(&sine_wave(0.5, 512));
        assert!(app.level().expect("level").speech_active);
        assert_eq!(app.chunks_received(), 1);
        assert!(!app.is_playback_on());
    }

    #[test]
    fn failed_listen_keeps_playback_wanted_but_not_on() {
        let mut app = MicGuiApp::empty();
        app.set_playback_enabled(true);
        app.listen_on("__no_such_device__");
        assert!(app.playback_enabled());
        assert!(!app.is_playback_on());
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("could not start listening")));
    }

    #[test]
    fn stop_listening_stops_active_playback_but_keeps_desired_state() {
        let mut app = MicGuiApp::empty();
        match SpeakerPlayback::start(48_000) {
            Ok(playback) => {
                app.playback = Some(playback);
                app.playback_enabled = true;
                assert!(app.is_playback_on());
                assert!(app.status_text().contains("playing back through speakers"));
                app.stop_listening();
                assert!(!app.is_playback_on());
                assert!(app.playback_enabled(), "desired state survives");
                assert!(app
                    .log
                    .iter()
                    .any(|entry| entry.contains("speaker playback stopped")));
            }
            Err(_) => {
                // No output device here (headless CI): the
                // hardware-free contract above is what matters.
                app.set_playback_enabled(true);
                assert!(app.playback_enabled());
                assert!(!app.is_playback_on());
            }
        }
    }

    #[test]
    fn refresh_devices_never_panics_without_hardware() {
        let mut app = MicGuiApp::empty();
        app.refresh_devices();
        let expected = list_input_devices()
            .map(|devices| devices.len())
            .unwrap_or(0);
        assert_eq!(app.device_count(), expected);
    }
}
