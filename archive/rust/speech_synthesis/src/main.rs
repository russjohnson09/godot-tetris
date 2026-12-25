//! Demo binary for the `speech_synthesis` library.
//!
//! With no arguments it speaks a short introduction through the default
//! audio output device. Pass words to speak them instead. If the last
//! argument ends with `.wav`, the speech is written to that file instead of
//! being played (useful on machines without audio hardware):
//!
//! ```sh
//! cargo run --release                                        # speak the intro
//! cargo run --release -- hello world                         # speak "hello world"
//! cargo run --release -- hello.wav                           # write the intro to hello.wav
//! cargo run --release -- hello world hello.wav               # write "hello world" to hello.wav
//! ```

use speech_synthesis::{pcm_to_wav, Speaker, SpeechSynthesizer, SAMPLE_RATE};
use std::process::ExitCode;
use std::time::Duration;

const DEFAULT_TEXT: &str = "Hello from speech synthesis. This is a small Rust library that turns text into speech, fully offline.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // A trailing `.wav` argument means "write the WAV to this file"
    // (mirrors the rust/soundboard demo binary).
    let (text_parts, wav_path) = match args.last() {
        Some(last) if last.to_lowercase().ends_with(".wav") => {
            (&args[..args.len() - 1], Some(last.clone()))
        }
        _ => (&args[..], None),
    };
    let text = if text_parts.is_empty() {
        DEFAULT_TEXT.to_string()
    } else {
        text_parts.join(" ")
    };

    let synthesizer = match SpeechSynthesizer::new() {
        Ok(synth) => synth,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (samples, rate) = match synthesizer.synthesize_pcm(&text) {
        Ok(pcm) => pcm,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    debug_assert_eq!(rate, SAMPLE_RATE);

    if let Some(path) = &wav_path {
        let wav = pcm_to_wav(&samples, rate);
        return match std::fs::write(path, &wav) {
            Ok(()) => {
                println!("wrote {path} ({} samples at {rate} Hz)", samples.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: could not write {path}: {e}");
                ExitCode::FAILURE
            }
        };
    }

    let speaker = match Speaker::new() {
        Ok(speaker) => speaker,
        Err(e) => {
            eprintln!("error: {e}");
            eprintln!(
                "tip: pass an output path ending in .wav to write the speech to a file instead"
            );
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = speaker.say(&text) {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }

    // Playback is asynchronous; wait for the utterance to finish (plus a
    // small buffer for the output device) so the process doesn't exit and
    // cut it off.
    let seconds = samples.len() as f64 / f64::from(rate);
    std::thread::sleep(Duration::from_secs_f64(seconds) + Duration::from_millis(250));
    ExitCode::SUCCESS
}
