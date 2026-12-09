//! Demo binary for the `microphone` library.
//!
//! With no arguments (or `list`) it lists the system's microphone/input
//! devices and reports whether one is available. `listen` captures from
//! the default microphone and prints the level of each chunk as it
//! arrives; `detect` listens for a few seconds and prints a one-shot
//! summary of what was heard.
//!
//! ```sh
//! cargo run --release              # list input devices
//! cargo run --release -- listen    # live levels for 5 seconds
//! cargo run --release -- listen 10 # live levels for 10 seconds
//! cargo run --release -- detect    # 3-second speech summary
//! cargo run --release -- detect 5 0.02 # 5 seconds, RMS threshold 0.02
//! ```
//!
//! On a machine without a microphone (headless server, CI runner) `list`
//! reports that none was found and exits with status 1.

use microphone::{
    default_input_device, detect_for, list_input_devices, LevelDetector, MicrophoneCapture,
    DEFAULT_THRESHOLD_RMS,
};
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("list" | "--list") => list(),
        Some("listen") => listen(parse_seconds(args.get(1), 5.0)),
        Some("detect") => detect(
            parse_seconds(args.get(1), 3.0),
            parse_threshold(args.get(2)),
        ),
        Some("help" | "--help" | "-h") => println!("{}", usage()),
        Some(other) => {
            eprintln!("Unknown command '{other}'\n\n{}", usage());
            std::process::exit(1);
        }
    }
}

fn usage() -> &'static str {
    "Usage:\n\
     \x20 microphone [list]                 list microphone/input devices\n\
     \x20 microphone listen [seconds]       print live levels for N seconds (default 5)\n\
     \x20 microphone detect [seconds] [threshold]  summarize N seconds (defaults 3, 0.01)"
}

fn parse_seconds(arg: Option<&String>, default: f64) -> Duration {
    match arg {
        None => Duration::from_secs_f64(default),
        Some(text) => match text.parse::<f64>() {
            Ok(seconds) if seconds > 0.0 => Duration::from_secs_f64(seconds),
            _ => {
                eprintln!("Invalid duration '{text}' (expected a positive number of seconds)");
                std::process::exit(1);
            }
        },
    }
}

fn parse_threshold(arg: Option<&String>) -> f32 {
    match arg {
        None => DEFAULT_THRESHOLD_RMS,
        Some(text) => match text.parse::<f32>() {
            Ok(threshold) if threshold >= 0.0 => threshold,
            _ => {
                eprintln!("Invalid threshold '{text}' (expected a number >= 0.0)");
                std::process::exit(1);
            }
        },
    }
}

fn no_microphone_hint(error: &dyn std::fmt::Display) -> ! {
    eprintln!("No microphone available: {error}");
    eprintln!(
        "Check a microphone is connected and enabled. On Ubuntu the sound \
         server should be running (try `pactl list sources` or `pw-cli ls Node`)."
    );
    std::process::exit(1);
}

fn list() {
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
                Err(e) => println!("Default microphone: none ({e})"),
            }
        }
        Ok(_) => {
            println!("No microphone/input devices found on this system.");
            println!(
                "On Ubuntu, check the mic is connected/enabled and that \
                 PipeWire or PulseAudio is running (`pactl list sources`)."
            );
            std::process::exit(1);
        }
        Err(e) => no_microphone_hint(&e),
    }
}

fn listen(duration: Duration) {
    let capture = match MicrophoneCapture::start() {
        Ok(capture) => capture,
        Err(e) => no_microphone_hint(&e),
    };
    let info = capture.info();
    println!(
        "Listening on '{}' ({} Hz, {} channel(s), {}) for {:.1}s — speak now…",
        info.device_name,
        info.sample_rate,
        info.channels,
        info.sample_format,
        duration.as_secs_f64()
    );
    let mut detector = LevelDetector::with_hangover(DEFAULT_THRESHOLD_RMS, 3);
    let deadline = Instant::now() + duration;
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        if remaining.is_zero() {
            break;
        }
        match capture.recv_timeout(remaining) {
            Ok(chunk) => {
                let level = detector.update(&chunk);
                println!(
                    "peak={:.3} rms={:.3} {}",
                    level.peak,
                    level.rms,
                    if level.speech_active {
                        "SPEECH"
                    } else {
                        "quiet"
                    }
                );
            }
            Err(_) => break,
        }
    }
    println!("Done listening.");
}

fn detect(duration: Duration, threshold_rms: f32) {
    println!(
        "Listening for {:.1}s (threshold {:.3}) — speak now…",
        duration.as_secs_f64(),
        threshold_rms
    );
    match detect_for(duration, threshold_rms) {
        Ok(level) => println!(
            "peak={:.3} rms={:.3} speech={}",
            level.peak, level.rms, level.speech_active
        ),
        Err(e) => no_microphone_hint(&e),
    }
}
