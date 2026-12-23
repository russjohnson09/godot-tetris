//! Demo binary for the `straycat_wrapper` library.
//!
//! Renders a song (by default the built-in "Mary Had a Little Lamb")
//! through a UTAU voicebank using the external straycat-rs resampler,
//! and writes the result as a WAV file (optionally playing it back):
//!
//! ```sh
//! cargo run --release -- --voicebank path/to/voicebank
//! cargo run --release -- --voicebank path/to/voicebank --play
//! cargo run --release -- --voicebank path/to/voicebank \
//!     --song my-song.tsv --out my-song.wav
//! ```
//!
//! A voicebank is not bundled (most forbid redistribution — see
//! `../docs/UTAU_RUST_SINGING_SYNTHESIS.MD`); point `--voicebank` at a
//! voicebank folder containing `oto.ini`. straycat-rs itself must be
//! installed separately (https://github.com/UtaUtaUtau/straycat-rs):
//! either on `PATH` or via `--straycat <path>`.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;
use straycat_wrapper::{
    mary_had_a_little_lamb, parse_note_sheet, render_song, write_wav, RenderOptions,
    StraycatResampler, Voicebank, DEFAULT_BEAT_SECONDS, DEFAULT_TEMPO_BPM,
};

const USAGE: &str = "\
usage: straycat_wrapper --voicebank <DIR> [OPTIONS]

required:
  --voicebank <DIR>     voicebank folder containing oto.ini

options:
  --straycat <EXE>      path to straycat-rs executable (default: search PATH)
  --song <FILE.tsv>     note sheet to render
                        (default: built-in \"Mary Had a Little Lamb\")
  --out <FILE.wav>      output WAV (default: <song>.wav next to the sheet,
                        or mary_had_a_little_lamb.wav for the built-in song)
  --play                play the rendered WAV through the default audio device
  --tempo <BPM>         tempo passed to straycat-rs (default 120)
  --beat-seconds <F>    seconds per quarter note (default 0.5)
  --flags <FLAGS>       straycat-rs flags string (default: none)
  --help, -h            show this help";

#[derive(Debug)]
struct Args {
    voicebank: PathBuf,
    straycat: Option<PathBuf>,
    song: Option<PathBuf>,
    out: Option<PathBuf>,
    play: bool,
    tempo: f64,
    beat_seconds: f64,
    flags: String,
}

enum CliExit {
    Help,
    Error(String),
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(CliExit::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(CliExit::Error(message)) => {
            eprintln!("error: {message}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn parse_args() -> Result<Args, CliExit> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut voicebank: Option<PathBuf> = None;
    let mut straycat = None;
    let mut song = None;
    let mut out = None;
    let mut play = false;
    let mut tempo = DEFAULT_TEMPO_BPM;
    let mut beat_seconds = DEFAULT_BEAT_SECONDS;
    let mut flags = String::new();
    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].as_str();
        // Options taking a value consume the next argument.
        let value = |i: &mut usize| -> Result<String, CliExit> {
            *i += 1;
            argv.get(*i)
                .cloned()
                .ok_or_else(|| CliExit::Error(format!("option {arg} needs a value")))
        };
        match arg {
            "--help" | "-h" => return Err(CliExit::Help),
            "--play" => play = true,
            "--voicebank" => voicebank = Some(PathBuf::from(value(&mut i)?)),
            "--straycat" => straycat = Some(PathBuf::from(value(&mut i)?)),
            "--song" => song = Some(PathBuf::from(value(&mut i)?)),
            "--out" => out = Some(PathBuf::from(value(&mut i)?)),
            "--flags" => flags = value(&mut i)?,
            "--tempo" => tempo = parse_number(&value(&mut i)?, arg)?,
            "--beat-seconds" => beat_seconds = parse_number(&value(&mut i)?, arg)?,
            other => return Err(CliExit::Error(format!("unknown option {other:?}"))),
        }
        i += 1;
    }
    let voicebank =
        voicebank.ok_or_else(|| CliExit::Error("--voicebank <DIR> is required".to_string()))?;
    Ok(Args {
        voicebank,
        straycat,
        song,
        out,
        play,
        tempo,
        beat_seconds,
        flags,
    })
}

fn parse_number(text: &str, option: &str) -> Result<f64, CliExit> {
    text.parse()
        .map_err(|_| CliExit::Error(format!("option {option} got invalid number {text:?}")))
}

fn run(args: &Args) -> Result<(), String> {
    let bank = Voicebank::load(&args.voicebank).map_err(|e| e.to_string())?;
    let resampler = match &args.straycat {
        Some(exe) => StraycatResampler::new(exe.clone()),
        None => StraycatResampler::find().map_err(|e| e.to_string())?,
    };
    println!(
        "rendering with {} + voicebank {}",
        resampler.exe().display(),
        bank.dir().display()
    );
    let notes = match &args.song {
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("could not read {}: {e}", path.display()))?;
            parse_note_sheet(&text).map_err(|e| e.to_string())?
        }
        None => mary_had_a_little_lamb().map_err(|e| e.to_string())?,
    };
    let opts = RenderOptions {
        tempo_bpm: args.tempo,
        beat_seconds: args.beat_seconds,
        velocity: 100.0,
        volume: 100.0,
        flags: args.flags.clone(),
    };
    let rendered = render_song(&notes, &bank, &resampler, &opts).map_err(|e| e.to_string())?;
    let out_path = args
        .out
        .clone()
        .unwrap_or_else(|| default_out_path(args.song.as_deref()));
    write_wav(&out_path, &rendered).map_err(|e| e.to_string())?;
    let seconds = rendered.samples.len() as f64 / rendered.sample_rate as f64;
    println!(
        "wrote {} ({seconds:.1} s, {} Hz)",
        out_path.display(),
        rendered.sample_rate
    );
    if args.play {
        play_wav(&out_path, Duration::from_secs_f64(seconds))?;
    }
    Ok(())
}

fn default_out_path(song: Option<&Path>) -> PathBuf {
    match song {
        Some(path) => path.with_extension("wav"),
        None => PathBuf::from("mary_had_a_little_lamb.wav"),
    }
}

fn play_wav(path: &Path, duration: Duration) -> Result<(), String> {
    use rodio::{Decoder, DeviceSinkBuilder};
    let bytes =
        std::fs::read(path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
    let sink = DeviceSinkBuilder::open_default_sink()
        .map_err(|e| format!("no audio output device available: {e}"))?;
    let source = Decoder::new(Cursor::new(bytes))
        .map_err(|e| format!("could not decode {}: {e}", path.display()))?;
    sink.mixer().add(source);
    // Playback is asynchronous; keep the sink alive for the song's length.
    std::thread::sleep(duration);
    Ok(())
}
