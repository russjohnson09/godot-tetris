//! Demo binary for the `tts_wrapper` library.
//!
//! ```sh
//! cargo run --release                        # speak a short introduction
//! cargo run --release -- hello world         # speak "hello world"
//! cargo run --release -- --voices            # list available OS voices
//! ```
//!
//! Speech goes through the operating system's own voices via the
//! [`tts`](https://crates.io/crates/tts) crate. On a machine without a
//! speech service (e.g. a Linux container with no Speech Dispatcher
//! daemon) the binary reports the error and exits non-zero; library
//! callers that prefer to degrade quietly can use
//! `tts_wrapper::best_effort_speaker()` instead.

use std::process::ExitCode;
use tts_wrapper::{Speaker, TtsSpeaker};

const DEFAULT_TEXT: &str =
    "Hello from tts wrapper. This is the preferred text to speech library in this repository.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let mut speaker = match TtsSpeaker::new() {
        Ok(speaker) => speaker,
        Err(e) => {
            eprintln!("error: {e}");
            eprintln!(
                "tip: install/enable your OS speech service \
                 (on Linux: the speech-dispatcher daemon)"
            );
            return ExitCode::FAILURE;
        }
    };

    if args.iter().any(|a| a == "--voices") {
        return list_voices(&speaker);
    }

    let text = if args.is_empty() {
        DEFAULT_TEXT.to_string()
    } else {
        args.join(" ")
    };
    match speaker.say_now(&text) {
        Ok(()) => {
            // Speech is queued asynchronously by the OS engine; give a
            // short utterance time to play before exiting.
            wait_until_quiet(&speaker);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn list_voices(speaker: &TtsSpeaker) -> ExitCode {
    match speaker.voice_names() {
        Ok(names) if names.is_empty() => {
            println!("(no voices reported by the OS speech service)");
            ExitCode::SUCCESS
        }
        Ok(names) => {
            for name in &names {
                println!("{name}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Polls `is_speaking` briefly so queued speech is not cut off when the
/// process exits. Bounded, so a stuck engine cannot hang the demo.
fn wait_until_quiet(speaker: &TtsSpeaker) {
    for _ in 0..100 {
        match speaker.is_speaking() {
            Ok(false) => return,
            Ok(true) => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(_) => return,
        }
    }
}
