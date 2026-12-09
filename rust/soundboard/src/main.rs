//! Demo binary for the `soundboard` library.
//!
//! With no arguments it plays "Twinkle Twinkle Little Star" through the
//! default audio output device. Given a file path argument it instead writes
//! the synthesized WAV to that file (useful on machines without audio
//! hardware):
//!
//! ```sh
//! cargo run --release -- twinkle.wav
//! cargo run --release            # play the tune
//! ```

use soundboard::{
    melody_duration_seconds, twinkle_twinkle_wav, Soundboard, DEFAULT_BEAT_SECONDS, TWINKLE_TWINKLE,
};
use std::time::Duration;

fn main() {
    if let Some(path) = std::env::args().nth(1) {
        match std::fs::write(&path, twinkle_twinkle_wav()) {
            Ok(()) => println!("Wrote Twinkle Twinkle Little Star WAV to {path}"),
            Err(e) => {
                eprintln!("Failed to write {path}: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    let board = match Soundboard::new() {
        Ok(board) => board,
        Err(e) => {
            eprintln!("Failed to open an audio device: {e}");
            std::process::exit(1);
        }
    };

    if let Err(e) = board.play_twinkle_twinkle() {
        eprintln!("Failed to play the tune: {e}");
        std::process::exit(1);
    }

    let seconds = melody_duration_seconds(TWINKLE_TWINKLE, DEFAULT_BEAT_SECONDS);
    println!("Playing Twinkle Twinkle Little Star ({seconds:.1}s)…");
    // Playback runs on rodio's mixer thread; keep this process (and the
    // Soundboard holding the device stream) alive until the tune ends.
    std::thread::sleep(Duration::from_secs_f32(seconds + 0.25));
}
