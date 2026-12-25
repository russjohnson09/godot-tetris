//! Demo binary for the `soundboard` library.
//!
//! With no arguments it plays "Twinkle Twinkle Little Star" through the
//! default audio output device. Pass `allstar` (or `all-star` / `--all-star`)
//! to play the opening phrase of Smash Mouth's "All Star" instead. The
//! built-in tunes are read from the tab-delimited note sheets in `notes/`;
//! pass a `.tsv` file path to play any note sheet of your own (see
//! `soundboard::parse_note_sheet` for the format). Given a non-`.tsv` file
//! path argument it instead writes the synthesized WAV to that file (useful
//! on machines without audio hardware); combining a flag or sheet with a
//! path writes that tune's WAV instead:
//!
//! ```sh
//! cargo run --release -- twinkle.wav
//! cargo run --release            # play Twinkle Twinkle Little Star
//! cargo run --release -- allstar # play the All Star opening phrase
//! cargo run --release -- win     # play the "you win" jingle
//! cargo run --release -- allstar all-star.wav # write the All Star WAV
//! cargo run --release -- notes/twinkle_twinkle.tsv          # play a sheet
//! cargo run --release -- my-song.tsv my-song.wav            # sheet -> WAV
//! ```

use soundboard::{
    all_star_opening, all_star_opening_wav, freak_on_a_leash, freak_on_a_leash_wav, funkytown,
    funkytown_wav, load_note_sheet, mary_had_a_little_lamb, mary_had_a_little_lamb_wav,
    melody_duration_seconds, ode_to_joy, ode_to_joy_wav, synthesize_melody, twinkle_twinkle,
    twinkle_twinkle_wav, you_win_jingle, you_win_jingle_wav, Note, Soundboard,
    DEFAULT_BEAT_SECONDS,
};
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let is_all_star_flag =
        |arg: &String| matches!(arg.as_str(), "allstar" | "all-star" | "--all-star");
    let is_mary_flag = |arg: &String| {
        matches!(
            arg.as_str(),
            "mary" | "mary-had-a-little-lamb" | "lamb" | "--mary"
        )
    };
    let is_ode_flag =
        |arg: &String| matches!(arg.as_str(), "ode" | "ode-to-joy" | "beethoven" | "--ode");
    let is_freak_flag = |arg: &String| {
        matches!(
            arg.as_str(),
            "freak" | "freak-on-a-leash" | "korn" | "--freak"
        )
    };
    let is_funky_flag = |arg: &String| {
        matches!(
            arg.as_str(),
            "funky" | "funkytown" | "funky-town" | "lipps" | "--funky"
        )
    };
    let is_win_flag = |arg: &String| {
        matches!(
            arg.as_str(),
            "win" | "you-win" | "you_win" | "jingle" | "you-win-jingle" | "--win"
        )
    };

    let play_all_star = args.iter().any(&is_all_star_flag);
    let play_mary = args.iter().any(&is_mary_flag);
    let play_ode = args.iter().any(&is_ode_flag);
    let play_freak = args.iter().any(&is_freak_flag);
    let play_funky = args.iter().any(&is_funky_flag);
    let play_win = args.iter().any(&is_win_flag);

    let is_melody_flag = |arg: &String| {
        is_all_star_flag(arg)
            || is_mary_flag(arg)
            || is_ode_flag(arg)
            || is_freak_flag(arg)
            || is_funky_flag(arg)
            || is_win_flag(arg)
    };

    // A `.tsv` argument is a note sheet to play; any other positional
    // argument (as before) is the WAV output path.
    let sheet_path = args
        .iter()
        .find(|arg| arg.to_ascii_lowercase().ends_with(".tsv"));
    let output_path = args
        .iter()
        .find(|arg| !is_melody_flag(arg) && Some(*arg) != sheet_path);

    let (melody_name, melody, wav_bytes): (String, Vec<Note>, Vec<u8>) =
        if let Some(path) = sheet_path {
            let melody = match load_note_sheet(path) {
                Ok(melody) => melody,
                Err(e) => {
                    eprintln!("Failed to load note sheet {path}: {e}");
                    std::process::exit(1);
                }
            };
            let wav_bytes = synthesize_melody(&melody, DEFAULT_BEAT_SECONDS);
            (path.clone(), melody, wav_bytes)
        } else if play_all_star {
            (
                "All Star (opening phrase)".to_string(),
                all_star_opening(),
                all_star_opening_wav(),
            )
        } else if play_mary {
            (
                "Mary Had a Little Lamb".to_string(),
                mary_had_a_little_lamb(),
                mary_had_a_little_lamb_wav(),
            )
        } else if play_ode {
            ("Ode to Joy".to_string(), ode_to_joy(), ode_to_joy_wav())
        } else if play_freak {
            (
                "Freak on a Leash".to_string(),
                freak_on_a_leash(),
                freak_on_a_leash_wav(),
            )
        } else if play_funky {
            (
                "Funkytown (synth riff)".to_string(),
                funkytown(),
                funkytown_wav(),
            )
        } else if play_win {
            (
                "You Win Jingle".to_string(),
                you_win_jingle(),
                you_win_jingle_wav(),
            )
        } else {
            (
                "Twinkle Twinkle Little Star".to_string(),
                twinkle_twinkle(),
                twinkle_twinkle_wav(),
            )
        };

    if let Some(path) = output_path {
        match std::fs::write(path, &wav_bytes) {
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

    if let Err(e) = board.play_wav(&wav_bytes) {
        eprintln!("Failed to play the tune: {e}");
        std::process::exit(1);
    }

    let seconds = melody_duration_seconds(&melody, DEFAULT_BEAT_SECONDS);
    println!("Playing {melody_name} ({seconds:.1}s)…");
    // Playback runs on rodio's mixer thread; keep this process (and the
    // Soundboard holding the device stream) alive until the tune ends.
    std::thread::sleep(Duration::from_secs_f32(seconds + 0.25));
}
