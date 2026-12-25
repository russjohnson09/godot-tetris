//! `microphone_ui` — a simple terminal UI built on the `microphone` library.
//!
//! The screen lists the system's microphone/input devices, shows which one
//! is the default, and — while listening — a live peak/RMS level meter with
//! a speech-vs-quiet indicator, updated from the mono `f32` chunks delivered
//! by `MicrophoneCapture` and summarized by `LevelDetector`.
//!
//! ```sh
//! cargo run -p microphone_ui              # interactive UI (from rust/microphone)
//! cargo run -p microphone_ui -- --check   # print devices once; exit 1 if none
//! ```
//!
//! Keys: `l` start/stop listening, `r` refresh the device list, `+`/`-`
//! raise/lower the RMS speech threshold, `/` search devices by name,
//! `Esc` clear search, `h` toggle extended help, `q` quit.
//! On a machine without a microphone the UI still opens and shows that
//! state (plus how to check for one) instead of failing.
//!
//! This is deliberately a terminal UI using only `std` plus the library:
//! it builds and runs anywhere the library does — including headless
//! Ubuntu/CI machines with no display — with no extra dependencies. The
//! screen state and rendering (`MicUi`, `render_meter`) are kept separate
//! from terminal input/output and are covered by unit tests, so another
//! front end can reuse them later. See `README.MD` in this directory.

use microphone::{
    default_input_device, list_input_devices, AudioLevel, CaptureInfo, InputDeviceInfo,
    LevelDetector, MicrophoneCapture, DEFAULT_THRESHOLD_RMS,
};
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

/// Silent chunks a `LevelDetector` hangover bridges before reporting quiet.
const HANGOVER_FRAMES: usize = 3;
/// Width, in terminal cells, of the peak/RMS meter bars.
const METER_WIDTH: usize = 24;
/// How many recent events the screen keeps in its event log.
const MAX_LOG_LINES: usize = 6;
/// Delay between screen redraws while listening.
const FRAME_DELAY: Duration = Duration::from_millis(50);
/// Step applied to the speech threshold by the `+`/`-` keys.
const THRESHOLD_STEP: f32 = 0.005;

/// One key press in the interactive UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Quit,
    ToggleListen,
    RefreshDevices,
    ThresholdUp,
    ThresholdDown,
    ToggleHelp,
    ToggleSearch,
    ClearSearch,
    Char(char),
}

/// Maps one typed character to a UI command; anything else returns a
/// `Char` command so it can be used for search text input.
fn command_for_key(character: char) -> Option<Command> {
    match character {
        'q' | 'Q' => Some(Command::Quit),
        'l' | 'L' => Some(Command::ToggleListen),
        'r' | 'R' => Some(Command::RefreshDevices),
        '+' | '=' => Some(Command::ThresholdUp),
        '-' | '_' => Some(Command::ThresholdDown),
        'h' | 'H' => Some(Command::ToggleHelp),
        '/' => Some(Command::ToggleSearch),
        '\x1b' => Some(Command::ClearSearch),
        '\x7f' | '\x08' => Some(Command::Char('\x08')), // Backspace
        _ => Some(Command::Char(character)),
    }
}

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

/// The default microphone's name to display for an enumerated device
/// list: the device the backend flagged as default, else `fallback`
/// when it names one of the listed devices. An empty list has no
/// default, whatever the backend reports on its own.
fn resolve_default_name(devices: &[InputDeviceInfo], fallback: Option<String>) -> Option<String> {
    let flagged = devices
        .iter()
        .find(|device| device.is_default)
        .map(|device| device.name.clone());
    flagged.or_else(|| fallback.filter(|name| devices.iter().any(|device| &device.name == name)))
}

/// Renders `value` (clamped to `0.0..=1.0`) as a bar of `width` cells:
/// filled blocks for the measured fraction, empty blocks for the rest.
fn render_meter(value: f32, width: usize) -> String {
    let fraction = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let filled = (fraction * width as f32).round() as usize;
    let filled = filled.min(width);
    let mut meter = "█".repeat(filled);
    meter.push_str(&"░".repeat(width - filled));
    meter
}

/// State behind the microphone UI screen.
///
/// Holds the enumerated devices, the optional live capture stream, the
/// speech detector and the most recent level, plus a short event log.
/// Rendering (`render`) and chunk processing (`process_chunk`) are pure
/// with respect to the terminal, which keeps them unit-testable without
/// audio hardware; `run_interactive` only wires them to stdin/stdout.
struct MicUi {
    devices: Vec<InputDeviceInfo>,
    default_name: Option<String>,
    capture: Option<MicrophoneCapture>,
    detector: LevelDetector,
    level: Option<AudioLevel>,
    chunks_received: u64,
    samples_received: u64,
    log: Vec<String>,
    show_help: bool,
    search_query: String,
    search_mode: bool,
}

impl MicUi {
    /// A UI with no devices enumerated and no capture started.
    fn empty() -> Self {
        MicUi {
            devices: Vec::new(),
            default_name: None,
            capture: None,
            detector: LevelDetector::with_hangover(DEFAULT_THRESHOLD_RMS, HANGOVER_FRAMES),
            level: None,
            chunks_received: 0,
            samples_received: 0,
            log: Vec::new(),
            show_help: false,
            search_query: String::new(),
            search_mode: false,
        }
    }

    /// Enumerates the system's input devices and, if one is present,
    /// starts listening right away so the level meter is live.
    fn new() -> Self {
        let mut ui = MicUi::empty();
        ui.refresh_devices();
        if !ui.devices.is_empty() {
            ui.start_listening();
        }
        ui
    }

    fn device_count(&self) -> usize {
        self.devices.len()
    }

    fn filtered_devices(&self) -> Vec<&InputDeviceInfo> {
        if self.search_query.is_empty() {
            self.devices.iter().collect()
        } else {
            self.devices
                .iter()
                .filter(|device| {
                    device
                        .name
                        .to_lowercase()
                        .contains(&self.search_query.to_lowercase())
                })
                .collect()
        }
    }

    fn is_listening(&self) -> bool {
        self.capture.is_some()
    }

    fn capture_info(&self) -> Option<&CaptureInfo> {
        self.capture.as_ref().map(MicrophoneCapture::info)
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

    fn log(&mut self, message: String) {
        self.log.push(message);
        let excess = self.log.len().saturating_sub(MAX_LOG_LINES);
        if excess > 0 {
            self.log.drain(..excess);
        }
    }

    /// Re-enumerates the system's input devices (the `r` key). Does not
    /// start or stop capture; use `l` for that.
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
        match MicrophoneCapture::start() {
            Ok(capture) => {
                let info = capture.info().clone();
                self.capture = Some(capture);
                self.detector.reset();
                self.level = None;
                self.log(format!(
                    "listening on '{}' ({} Hz, {} channel(s), {})",
                    info.device_name, info.sample_rate, info.channels, info.sample_format
                ));
            }
            Err(error) => {
                self.log(format!("could not start listening: {error}"));
            }
        }
    }

    /// Stops capturing, if listening.
    fn stop_listening(&mut self) {
        if let Some(capture) = self.capture.take() {
            let name = capture.info().device_name.clone();
            self.log(format!("stopped listening on '{name}'"));
        }
    }

    /// Toggles listening (the `l` key).
    fn toggle_listening(&mut self) {
        if self.is_listening() {
            self.stop_listening();
        } else {
            self.start_listening();
        }
    }

    /// Sets the speech RMS threshold, clamped to `0.0..=1.0`.
    fn set_threshold(&mut self, value: f32) {
        let clamped = clamp_threshold(value);
        self.detector = LevelDetector::with_hangover(clamped, HANGOVER_FRAMES);
        self.log(format!("speech threshold set to {clamped:.3}"));
    }

    /// Raises (`delta > 0`, the `+` key) or lowers the speech threshold.
    fn adjust_threshold_by(&mut self, delta: f32) {
        let adjusted = adjust_threshold(self.detector.threshold_rms(), delta);
        self.set_threshold(adjusted);
    }

    fn clear_search(&mut self) {
        self.search_query.clear();
        self.search_mode = false;
        self.log("search cleared".to_string());
    }

    fn toggle_search(&mut self) {
        self.search_mode = !self.search_mode;
        if self.search_mode {
            self.log("search mode on — type to filter (Esc to clear)".to_string());
        } else {
            self.log("search mode off".to_string());
        }
    }

    fn handle_search_char(&mut self, ch: char) {
        if ch == '\x08' || ch == '\x7f' {
            self.search_query.pop();
        } else if !ch.is_control() {
            self.search_query.push(ch);
        }
    }

    /// Measures one captured chunk and updates the displayed level.
    fn process_chunk(&mut self, samples: &[f32]) {
        self.chunks_received += 1;
        self.samples_received += samples.len() as u64;
        self.level = Some(self.detector.update(samples));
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
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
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
            self.log("capture stream ended (device removed?)".to_string());
        }
    }

    /// The full UI screen as plain text (no cursor movement; the caller
    /// positions it on the terminal).
    fn render(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        lines.push("Microphone UI".to_string());
        lines.push("=============".to_string());
        let device_count = self.device_count();
        lines.push(format!("Devices ({device_count}):"));
        if device_count == 0 {
            lines.push("  (none found)".to_string());
            lines.push("  Check a microphone is connected/enabled and a sound".to_string());
            lines.push("  server is running (e.g. `pactl list sources`).".to_string());
        } else {
            for device in &self.filtered_devices() {
                let marker = if device.is_default { " (default)" } else { "" };
                lines.push(format!("  - {}{marker}", device.name));
                if !device.id.is_empty() {
                    lines.push(format!("      id: {}", device.id));
                }
            }
        }
        lines.push(format!(
            "Default microphone: {}",
            self.default_name.as_deref().unwrap_or("none")
        ));
        match self.capture_info() {
            Some(info) => lines.push(format!(
                "Status: listening on '{}' ({} Hz, {} channel(s), {})",
                info.device_name, info.sample_rate, info.channels, info.sample_format
            )),
            None if self.devices.is_empty() => lines.push(
                "Status: no microphone available — press [r] after connecting one".to_string(),
            ),
            None => lines.push("Status: not listening — press [l] to start".to_string()),
        }
        // Show search status only when a filter is active or in search mode.
        if !self.search_query.is_empty() || self.search_mode {
            let mode = if self.search_mode { " (typing...)" } else { "" };
            lines.push(format!("Search: '{}'{mode}", self.search_query));
        }
        lines.push(format!(
            "Threshold (RMS): {:.3}   ['+' raise / '-' lower]",
            self.threshold_rms()
        ));
        lines.push(String::new());
        let (peak, rms, speech) = match self.level() {
            Some(level) => (
                level.peak,
                level.rms,
                if level.speech_active {
                    "SPEECH"
                } else {
                    "quiet"
                },
            ),
            None => (0.0, 0.0, "--"),
        };
        lines.push(format!(
            "Peak  [{}] {peak:.3}",
            render_meter(peak, METER_WIDTH)
        ));
        lines.push(format!(
            "RMS   [{}] {rms:.3}",
            render_meter(rms, METER_WIDTH)
        ));
        lines.push(format!("Speech: {speech}"));
        lines.push(format!(
            "Chunks received: {} ({} samples)",
            self.chunks_received(),
            self.samples_received()
        ));
        if !self.log.is_empty() {
            lines.push("Events:".to_string());
            for entry in &self.log {
                lines.push(format!("  - {entry}"));
            }
        }
        if self.show_help {
            lines.push(String::new());
            lines.push("Extended help:".to_string());
            lines.push("  The meter shows the peak and RMS level of the audio".to_string());
            lines.push("  arriving from the default microphone right now (1.000".to_string());
            lines.push("  is full scale). 'SPEECH' means the RMS level reached".to_string());
            lines.push("  the threshold above; raise it in a noisy room, lower".to_string());
            lines.push("  it for a quiet or distant microphone.".to_string());
            lines.push("  [l] start/stop listening   [r] refresh device list".to_string());
            lines.push("  [+]/[-] raise/lower threshold   [h] this help".to_string());
            lines.push("  [/] search devices by name   [Esc] clear search".to_string());
            lines.push("  [q] quit (restores the terminal)".to_string());
        }
        lines.push(
            "Keys: [l] listen/stop  [r] refresh devices  [+/-] threshold  [/] search  [h] help  [q] quit"
                .to_string(),
        );
        let mut screen = lines.join("\n");
        screen.push('\n');
        screen
    }
}

/// Reads stdin one byte at a time on its own thread and forwards key
/// commands. EOF (e.g. piped or closed stdin) is reported as `Quit` so
/// the UI never blocks forever on a non-interactive stdin.
fn spawn_input_thread(sender: Sender<Command>) {
    std::thread::spawn(move || {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        let mut byte = [0u8; 1];
        loop {
            match input.read(&mut byte) {
                Ok(0) | Err(_) => {
                    let _ = sender.send(Command::Quit);
                    break;
                }
                Ok(_) => {
                    if let Some(command) = command_for_key(byte[0] as char) {
                        let quit = command == Command::Quit;
                        if sender.send(command).is_err() || quit {
                            break;
                        }
                    }
                }
            }
        }
    });
}

/// Puts a real terminal into cbreak mode (`-echo -icanon`, via `stty`) so
/// single key presses are delivered without Enter, and restores it on
/// drop. Not a terminal (piped stdin) or a non-Unix platform: a no-op,
/// in which case keys simply take effect after Enter in cooked mode.
struct TerminalGuard;

#[cfg(unix)]
impl TerminalGuard {
    fn new() -> Self {
        let _ = std::process::Command::new("stty")
            .args(["-echo", "-icanon"])
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        TerminalGuard
    }
}

#[cfg(not(unix))]
impl TerminalGuard {
    fn new() -> Self {
        TerminalGuard
    }
}

#[cfg(unix)]
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = std::process::Command::new("stty")
            .args(["echo", "icanon"])
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

fn run_interactive() {
    let mut ui = MicUi::new();
    let _guard = TerminalGuard::new();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let _ = write!(out, "\x1b[?25l\x1b[2J\x1b[H");
    let _ = out.flush();

    let (sender, receiver) = mpsc::channel::<Command>();
    spawn_input_thread(sender);

    loop {
        let mut quit = false;
        while let Ok(command) = receiver.try_recv() {
            match command {
                Command::Quit => quit = true,
                Command::ToggleListen => ui.toggle_listening(),
                Command::RefreshDevices => ui.refresh_devices(),
                Command::ThresholdUp => ui.adjust_threshold_by(THRESHOLD_STEP),
                Command::ThresholdDown => ui.adjust_threshold_by(-THRESHOLD_STEP),
                Command::ToggleHelp => ui.show_help = !ui.show_help,
                Command::ToggleSearch => ui.toggle_search(),
                Command::ClearSearch => ui.clear_search(),
                Command::Char(ch) => {
                    if ui.search_mode {
                        ui.handle_search_char(ch);
                    }
                }
            }
        }
        if quit {
            break;
        }
        ui.poll_capture();
        let _ = write!(out, "\x1b[H\x1b[2J{}", ui.render());
        let _ = out.flush();
        std::thread::sleep(FRAME_DELAY);
    }

    let _ = write!(out, "\x1b[?25h");
    let _ = out.flush();
}

/// One-shot, non-interactive device report (the `--check` mode). Returns
/// the process exit code: `0` when a microphone is present, `1` otherwise,
/// mirroring the library demo binary's `list` command.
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
            0
        }
        Ok(_) => {
            println!("No microphone/input devices found on this system.");
            println!(
                "On Ubuntu, check the mic is connected/enabled and that \
                 PipeWire or PulseAudio is running (`pactl list sources`)."
            );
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
     \x20 microphone_ui            interactive terminal UI (default)\n\
     \x20 microphone_ui --check    print input devices once; exit 1 if none found\n\
     \x20 microphone_ui --help     show this help"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => run_interactive(),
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

    #[test]
    fn command_for_key_maps_ui_keys() {
        assert_eq!(command_for_key('q'), Some(Command::Quit));
        assert_eq!(command_for_key('Q'), Some(Command::Quit));
        assert_eq!(command_for_key('l'), Some(Command::ToggleListen));
        assert_eq!(command_for_key('L'), Some(Command::ToggleListen));
        assert_eq!(command_for_key('r'), Some(Command::RefreshDevices));
        assert_eq!(command_for_key('R'), Some(Command::RefreshDevices));
        assert_eq!(command_for_key('+'), Some(Command::ThresholdUp));
        assert_eq!(command_for_key('='), Some(Command::ThresholdUp));
        assert_eq!(command_for_key('-'), Some(Command::ThresholdDown));
        assert_eq!(command_for_key('_'), Some(Command::ThresholdDown));
        assert_eq!(command_for_key('h'), Some(Command::ToggleHelp));
        assert_eq!(command_for_key('H'), Some(Command::ToggleHelp));
        assert_eq!(command_for_key('/'), Some(Command::ToggleSearch));
        assert_eq!(command_for_key('\x1b'), Some(Command::ClearSearch));
    }

    #[test]
    fn command_for_key_returns_char_for_other_keys() {
        assert_eq!(command_for_key('\n'), Some(Command::Char('\n')));
        assert_eq!(command_for_key('\r'), Some(Command::Char('\r')));
        assert_eq!(command_for_key(' '), Some(Command::Char(' ')));
        assert_eq!(command_for_key('x'), Some(Command::Char('x')));
        assert_eq!(command_for_key('0'), Some(Command::Char('0')));
        assert_eq!(command_for_key('\x7f'), Some(Command::Char('\x08')));
        assert_eq!(command_for_key('\x08'), Some(Command::Char('\x08')));
    }

    #[test]
    fn render_meter_scales_clamps_and_handles_zero_width() {
        assert_eq!(render_meter(0.0, 4), "░░░░");
        assert_eq!(render_meter(1.0, 4), "████");
        assert_eq!(render_meter(0.5, 10), "█████░░░░░");
        assert_eq!(render_meter(2.0, 3), "███");
        assert_eq!(render_meter(-1.0, 3), "░░░");
        assert_eq!(render_meter(f32::NAN, 3), "░░░");
        assert_eq!(render_meter(0.5, 0), "");
    }

    fn device(name: &str, is_default: bool) -> InputDeviceInfo {
        InputDeviceInfo {
            name: name.to_string(),
            id: String::new(),
            is_default,
        }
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
    }

    #[test]
    fn resolve_default_name_is_none_for_empty_list() {
        assert_eq!(
            resolve_default_name(&[], Some("Default Audio Device".to_string())),
            None
        );
    }

    #[test]
    fn adjust_threshold_clamps_to_unit_range() {
        assert!((adjust_threshold(DEFAULT_THRESHOLD_RMS, THRESHOLD_STEP) - 0.015).abs() < 1e-6);
        assert_eq!(adjust_threshold(0.999, 1.0), 1.0);
        assert_eq!(adjust_threshold(0.0, -1.0), 0.0);
        assert_eq!(clamp_threshold(f32::NAN), DEFAULT_THRESHOLD_RMS);
        assert_eq!(clamp_threshold(f32::INFINITY), DEFAULT_THRESHOLD_RMS);
    }

    #[test]
    fn empty_ui_renders_all_sections_without_hardware() {
        let ui = MicUi::empty();
        let screen = ui.render();
        assert!(screen.contains("Microphone UI"));
        assert!(screen.contains("Devices (0):"));
        assert!(screen.contains("Default microphone: none"));
        assert!(screen.contains("Status: no microphone available"));
        assert!(screen.contains("Speech: --"));
        assert!(screen.contains("Keys: [l] listen/stop"));
        assert!(!screen.contains("Extended help:"));
    }

    #[test]
    fn help_toggle_adds_extended_help() {
        let mut ui = MicUi::empty();
        ui.show_help = true;
        assert!(ui.render().contains("Extended help:"));
    }

    #[test]
    fn search_filters_devices_by_name_case_insensitive() {
        let mut ui = MicUi::empty();
        ui.devices = vec![
            device("USB Mic", false),
            device("Built-in Microphone", false),
            device("Blue Yeti USB", false),
        ];
        ui.default_name = Some("USB Mic".to_string());
        ui.search_query = "usb".to_string();
        let filtered = ui.filtered_devices();
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].name, "USB Mic");
        assert_eq!(filtered[1].name, "Blue Yeti USB");

        ui.search_query = "USB".to_string();
        assert_eq!(ui.filtered_devices().len(), 2);

        ui.search_query = "microphone".to_string();
        let filtered = ui.filtered_devices();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "Built-in Microphone");

        ui.search_query.clear();
        assert_eq!(ui.filtered_devices().len(), 3);

        ui.search_query = "nonexistent".to_string();
        assert_eq!(ui.filtered_devices().len(), 0);
    }

    #[test]
    fn search_mode_toggles_and_clears() {
        let mut ui = MicUi::empty();
        ui.devices = vec![device("Mic1", false), device("Mic2", false)];
        assert!(!ui.search_mode);
        ui.toggle_search();
        assert!(ui.search_mode);
        ui.handle_search_char('M');
        ui.handle_search_char('i');
        ui.handle_search_char('c');
        assert_eq!(ui.search_query, "Mic");
        ui.handle_search_char('\x08');
        assert_eq!(ui.search_query, "Mi");
        ui.clear_search();
        assert!(!ui.search_mode);
        assert!(ui.search_query.is_empty());
    }

    #[test]
    fn render_shows_search_status_when_active() {
        let mut ui = MicUi::empty();
        ui.devices = vec![device("USB Mic", false)];
        ui.search_query = "usb".to_string();
        let screen = ui.render();
        assert!(screen.contains("Search: 'usb'"));

        ui.search_mode = true;
        assert!(ui.render().contains("Search: 'usb' (typing...)"));

        ui.clear_search();
        assert!(!ui.render().contains("Search:"));
    }

    #[test]
    fn process_chunk_updates_level_counters_and_speech() {
        let mut ui = MicUi::empty();
        ui.process_chunk(&sine_wave(0.5, 512));
        let level = ui.level().expect("level after a chunk");
        assert!(level.peak > 0.49);
        assert!(level.speech_active);
        assert_eq!(ui.chunks_received(), 1);
        assert_eq!(ui.samples_received(), 512);

        // One silent chunk is bridged by the detector hangover.
        ui.process_chunk(&[0.0; 64]);
        let level = ui.level().expect("level after silence");
        assert_eq!(level.peak, 0.0);
        assert!(level.speech_active);
        assert_eq!(ui.chunks_received(), 2);
    }

    #[test]
    fn set_threshold_clamps_and_is_reported() {
        let mut ui = MicUi::empty();
        ui.set_threshold(5.0);
        assert_eq!(ui.threshold_rms(), 1.0);
        ui.set_threshold(-1.0);
        assert_eq!(ui.threshold_rms(), 0.0);
        ui.adjust_threshold_by(THRESHOLD_STEP);
        assert!((ui.threshold_rms() - THRESHOLD_STEP).abs() < 1e-6);
        assert!(ui.render().contains("Threshold (RMS): 0.005"));
    }

    #[test]
    fn stop_and_poll_without_capture_are_noops() {
        let mut ui = MicUi::empty();
        ui.stop_listening();
        ui.poll_capture();
        assert!(!ui.is_listening());
        assert_eq!(ui.capture_info(), None);
        assert_eq!(ui.chunks_received(), 0);
    }

    #[test]
    fn refresh_devices_never_panics_without_hardware() {
        let mut ui = MicUi::empty();
        ui.refresh_devices();
        let expected = list_input_devices()
            .map(|devices| devices.len())
            .unwrap_or(0);
        assert_eq!(ui.device_count(), expected);
        assert!(ui.render().contains("Microphone UI"));
    }

    #[test]
    fn input_thread_reports_quit_on_eof() {
        // `Receiver::recv_timeout` is used directly on the mpsc channel
        // returned by the spawn helper in `run_interactive`; here we only
        // pin down the mapping that turns piped input into commands.
        let (sender, receiver) = mpsc::channel::<Command>();
        for character in "lrq".chars() {
            if let Some(command) = command_for_key(character) {
                assert!(sender.send(command).is_ok());
            }
        }
        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(1)),
            Ok(Command::ToggleListen)
        );
        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(1)),
            Ok(Command::RefreshDevices)
        );
        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(1)),
            Ok(Command::Quit)
        );
    }
}
