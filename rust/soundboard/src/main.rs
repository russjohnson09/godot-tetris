//! Demo binary for the `soundboard` library.
//!
//! With no arguments it plays "Twinkle Twinkle Little Star" through the
//! default audio output device. Pass `allstar` (or `all-star` / `--all-star`)
//! to play the opening phrase of Smash Mouth's "All Star" instead. Given a
//! file path argument it instead writes the synthesized WAV to that file
//! (useful on machines without audio hardware); combining `allstar` with a
//! path writes the All Star WAV instead of the Twinkle WAV:
//!
//! ```sh
//! cargo run --release -- twinkle.wav
//! cargo run --release            # play Twinkle Twinkle Little Star
//! cargo run --release -- allstar # play the All Star opening phrase
//! cargo run --release -- allstar all-star.wav # write the All Star WAV
//! ```

use soundboard::{
    all_star_opening_wav, melody_duration_seconds, twinkle_twinkle_wav, Soundboard,
    ALL_STAR_OPENING, DEFAULT_BEAT_SECONDS, TWINKLE_TWINKLE,
};
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let play_all_star = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "allstar" | "all-star" | "--all-star"));
    let output_path = args
        .iter()
        .find(|arg| !matches!(arg.as_str(), "allstar" | "all-star" | "--all-star"));

    let (melody_name, melody, wav_bytes) = if play_all_star {
        (
            "All Star (opening phrase)",
            ALL_STAR_OPENING,
            all_star_opening_wav(),
        )
    } else {
        (
            "Twinkle Twinkle Little Star",
            TWINKLE_TWINKLE,
            twinkle_twinkle_wav(),
        )
    };

    if let Some(path) = output_path {
        match std::fs::write(path, wav_bytes) {
            Ok(()) => println!("Wrote {melody_name} WAV to {path}"),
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

    let play_result = if play_all_star {
        board.play_all_star()
    } else {
        board.play_twinkle_twinkle()
    };
    if let Err(e) = play_result {
        eprintln!("Failed to play the tune: {e}");
        std::process::exit(1);
    }

    let seconds = melody_duration_seconds(melody, DEFAULT_BEAT_SECONDS);
    println!("Playing {melody_name} ({seconds:.1}s)…");
    // Playback runs on rodio's mixer thread; keep this process (and the
    // Soundboard holding the device stream) alive until the tune ends.
    std::thread::sleep(Duration::from_secs_f32(seconds + 0.25));
}
