//! `a4_virtual_mic` — demo binary for the virtual A4 microphone crate.
//!
//! With no arguments it creates the virtual microphone, streams a
//! constant 440 Hz (A4) tone into it, and keeps running until you press
//! `q` + Enter (or it exits on EOF). Other applications can then select
//! "A4 Virtual Microphone" as their microphone input and will hear A4.
//!
//! ```sh
//! cargo run -p a4_virtual_mic                     # virtual mic, until q+Enter
//! cargo run -p a4_virtual_mic -- --duration 30   # virtual mic for 30 seconds
//! cargo run -p a4_virtual_mic -- --listen        # virtual mic fed by the default microphone
//! cargo run -p a4_virtual_mic -- --mic <source>  # virtual mic fed by that named microphone
//! cargo run -p a4_virtual_mic -- listen [--mic <source>] [--duration 30]
//! cargo run -p a4_virtual_mic -- --check          # pactl/paplay/server report
//! cargo run -p a4_virtual_mic -- --stop           # unload a leftover virtual mic
//! cargo run -p a4_virtual_mic -- speaker          # play A4 to the speakers, 10 s
//! cargo run -p a4_virtual_mic -- wav [a4.wav]     # write an A4 WAV file
//! ```
//!
//! On a machine without `pactl` (package `pulseaudio-utils`) or without a
//! running PulseAudio/PipeWire sound server, the virtual modes report a
//! clean error and exit 1; `wav` works anywhere. See `README.MD` here.

use a4_virtual_mic::{
    a4_wav_bytes, default_source, pactl_available, paplay_available, server_reachable,
    unload_virtual_mic_modules, virtual_source_present, A4PaplayPlayer, A4Speaker, MicPassthrough,
    VirtualMicConfig, VirtualMicrophone, A4_FREQUENCY_HZ, DEFAULT_AMPLITUDE, DEFAULT_SAMPLE_RATE,
};
use std::io::{BufRead, Write};
use std::time::{Duration, Instant};

/// How long the `speaker` mode plays when no `--duration` is given.
const DEFAULT_SPEAKER_SECONDS: f64 = 10.0;
/// How long the WAV written by `wav` mode is when no `--seconds` is given.
const DEFAULT_WAV_SECONDS: f32 = 5.0;

/// Parses a positive, finite number of seconds.
fn parse_positive_seconds(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(seconds) if seconds.is_finite() && seconds > 0.0 => Ok(seconds),
        _ => Err(format!(
            "invalid duration '{text}' (expected a positive number of seconds)"
        )),
    }
}

/// Parses a peak amplitude, which must be finite and within `0.0..=1.0`.
fn parse_amplitude(text: &str) -> Result<f32, String> {
    match text.parse::<f32>() {
        Ok(amplitude) if amplitude.is_finite() && (0.0..=1.0).contains(&amplitude) => Ok(amplitude),
        _ => Err(format!(
            "invalid amplitude '{text}' (expected a number between 0.0 and 1.0)"
        )),
    }
}

/// Options shared by the `run` (virtual mic) and `speaker` modes.
/// `listen`/`mic_source` switch the virtual mic's feed from the
/// generated A4 tone to a real microphone (see [`MicPassthrough`]);
/// they are meaningless (and ignored) for `speaker` mode parsing.
#[derive(Clone, Debug, PartialEq)]
struct PlayOptions {
    duration: Option<Duration>,
    amplitude: f32,
    listen: bool,
    mic_source: Option<String>,
}

impl Default for PlayOptions {
    fn default() -> Self {
        PlayOptions {
            duration: None,
            amplitude: DEFAULT_AMPLITUDE,
            listen: false,
            mic_source: None,
        }
    }
}

/// Parses `--duration <seconds>` / `--seconds <seconds>`,
/// `--amplitude <0.0..=1.0>` (both `--flag value` and `--flag=value`),
/// the boolean `--listen`, and `--mic <source>` / `--source <source>`
/// (naming a microphone implies `--listen`).
/// Returns the options, or an error message to show with the usage text.
fn parse_play_options(args: &[String]) -> Result<PlayOptions, String> {
    let mut options = PlayOptions::default();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        let (name, inline_value) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value.to_string())),
            _ => (arg.as_str(), None),
        };
        match name {
            "--duration" | "--seconds" => {
                let value = take_value(args, &mut index, inline_value, name)?;
                options.duration = Some(Duration::from_secs_f64(parse_positive_seconds(&value)?));
            }
            "--amplitude" => {
                let value = take_value(args, &mut index, inline_value, name)?;
                options.amplitude = parse_amplitude(&value)?;
            }
            "--listen" => {
                if inline_value.is_some() {
                    return Err("flag '--listen' does not take a value".to_string());
                }
                options.listen = true;
            }
            "--mic" | "--source" => {
                let value = take_value(args, &mut index, inline_value, name)?;
                options.mic_source = Some(value);
                options.listen = true;
            }
            other => return Err(format!("unknown argument '{other}'")),
        }
        index += 1;
    }
    Ok(options)
}

/// Resolves a flag's value from `--flag=value` or the following argument.
fn take_value(
    args: &[String],
    index: &mut usize,
    inline_value: Option<String>,
    flag: &str,
) -> Result<String, String> {
    if let Some(value) = inline_value {
        return Ok(value);
    }
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("flag '{flag}' expects a value"))
}

fn usage() -> &'static str {
    "Usage:\n\
     \x20 a4_virtual_mic [--duration <seconds>] [--amplitude <0.0..=1.0>]\n\
     \x20     create the virtual microphone and stream constant A4 (440 Hz) into it;\n\
     \x20     runs until 'q' + Enter or EOF (with --duration: for that long)\n\
     \x20 a4_virtual_mic [--listen] [--mic <source>] [--duration <seconds>]\n\
     \x20     create the virtual microphone fed by a real microphone instead of A4:\n\
     \x20     --listen relays the sound server's default source, --mic <source>\n\
     \x20     relays the named pactl source (see `pactl list sources short`);\n\
     \x20     `listen` as a subcommand is the same as --listen\n\
     \x20 a4_virtual_mic speaker [--duration <seconds>] [--amplitude <0.0..=1.0>]\n\
     \x20     play A4 to the default output device (speakers) instead (default 10 s)\n\
     \x20 a4_virtual_mic wav [path] [--seconds <seconds>] [--amplitude <0.0..=1.0>]\n\
     \x20     write A4 as a WAV file (default path a4.wav, default 5 s)\n\
     \x20 a4_virtual_mic --check   report pactl/paplay/sound-server/virtual-mic state\n\
     \x20 a4_virtual_mic --stop    unload a leftover virtual microphone (same defaults)\n\
     \x20 a4_virtual_mic --help    show this help"
}

fn fail(message: &str) -> ! {
    eprintln!("{message}\n\n{}", usage());
    std::process::exit(1);
}

/// Sleeps in short slices so a long `--duration` stays interruptible-feeling
/// in logs and never overshoots by much.
fn sleep_for(duration: Duration) {
    let deadline = Instant::now() + duration;
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        if remaining.is_zero() {
            break;
        }
        std::thread::sleep(remaining.min(Duration::from_millis(100)));
    }
}

/// Default mode: create the virtual microphone, feed it (A4 by
/// default, or a real microphone with `--listen`/`--mic`), wait, then
/// unload everything again. Returns the process exit code.
fn run_virtual(options: PlayOptions) -> i32 {
    let config = VirtualMicConfig::default();
    let mic = match VirtualMicrophone::create(&config) {
        Ok(mic) => mic,
        Err(error) => {
            eprintln!("Could not create the virtual microphone: {error}");
            eprintln!(
                "On Ubuntu: `sudo apt install pulseaudio-utils libasound2-dev`, make \
                 sure PipeWire/PulseAudio is running (`pactl info`), then retry. \
                 `a4_virtual_mic --check` reports the details."
            );
            return 1;
        }
    };
    println!(
        "Virtual microphone '{}' is ready (modules: sink {}, source {}).",
        config.description,
        mic.sink_module_id(),
        mic.source_module_id()
    );
    println!(
        "Select source '{}' as the microphone in your recording app",
        config.source_name
    );
    println!(
        "  verify with: pactl list sources short | grep {}",
        config.source_name
    );
    // Feed the virtual mic: either listen in on a real microphone
    // (a server-side loopback into the sink) or stream the A4 tone.
    let passthrough = if options.listen {
        match MicPassthrough::start_from_default(&config, options.mic_source.as_deref()) {
            Ok(relay) => {
                println!(
                    "Listening in on microphone '{}' (loopback module {} into sink '{}')…",
                    relay.source_name(),
                    relay.module_id(),
                    config.sink_name
                );
                Some(relay)
            }
            Err(error) => {
                eprintln!("Could not listen in on a microphone: {error}");
                eprintln!(
                    "Name one explicitly with --mic <source> (see \
                     `pactl list sources short`), or make another microphone \
                     the server default (`pactl set-default-source <source>`)."
                );
                let _ = mic.stop();
                return 1;
            }
        }
    } else {
        println!("Streaming constant A4 (440 Hz)…");
        None
    };

    let player = if passthrough.is_none() {
        match A4PaplayPlayer::to_sink(
            Some(&config.sink_name),
            DEFAULT_SAMPLE_RATE,
            options.amplitude,
        ) {
            Ok(player) => Some(player),
            Err(error) => {
                eprintln!("Could not start streaming to the virtual sink: {error}");
                let _ = mic.stop();
                return 1;
            }
        }
    } else {
        None
    };

    match options.duration {
        Some(duration) => {
            println!(
                "for {:.1}s (then the virtual microphone is removed)…",
                duration.as_secs_f64()
            );
            sleep_for(duration);
        }
        None => {
            println!("Press q + Enter to stop (EOF also stops).");
            let stdin = std::io::stdin();
            for line in stdin.lock().lines() {
                match line {
                    Ok(line) if line.trim().eq_ignore_ascii_case("q") => break,
                    Ok(_) => continue,
                    Err(_) => break,
                }
            }
        }
    }

    if let Some(player) = &player {
        if !player.is_streaming() {
            eprintln!(
                "Warning: the paplay feeder stopped early — is the sink '{}' present \
                 (`pactl list sinks short`)?",
                config.sink_name
            );
        }
    }
    if let Some(player) = player {
        let _ = player.stop();
    }
    let mut cleanup_failed = false;
    if let Some(relay) = passthrough {
        if let Err(error) = relay.stop() {
            eprintln!(
                "Could not stop listening in on '{}' ({error}); clean up with:",
                relay.source_name()
            );
            eprintln!("  a4_virtual_mic --stop");
            cleanup_failed = true;
        }
    }
    match mic.stop() {
        Ok(()) => println!("Virtual microphone stopped and unloaded."),
        Err(error) => {
            eprintln!("Could not unload the virtual microphone ({error}); clean up with:");
            eprintln!("  a4_virtual_mic --stop");
            return 1;
        }
    }
    if cleanup_failed {
        1
    } else {
        0
    }
}

/// `speaker` mode: play A4 to the default output device via cpal.
fn run_speaker(options: PlayOptions) -> i32 {
    let duration = options
        .duration
        .unwrap_or_else(|| Duration::from_secs_f64(DEFAULT_SPEAKER_SECONDS));
    let speaker = match A4Speaker::start(options.amplitude) {
        Ok(speaker) => speaker,
        Err(error) => {
            eprintln!("Could not play to the speakers: {error}");
            eprintln!(
                "Check an output device exists and a sound server is running \
                 (`pactl info` sequence). The `wav` mode works without audio hardware."
            );
            return 1;
        }
    };
    let info = speaker.info();
    println!(
        "Playing constant A4 ({:.0} Hz) on '{}' ({} Hz, {} channel(s), {}) for {:.1}s…",
        A4_FREQUENCY_HZ,
        info.device_name,
        info.sample_rate,
        info.channels,
        info.sample_format,
        duration.as_secs_f64()
    );
    sleep_for(duration);
    println!("Done playing.");
    0
}

/// `wav` mode: write the constant A4 tone to a WAV file.
fn run_wav(args: &[String]) -> i32 {
    let mut path: Option<String> = None;
    let mut seconds = DEFAULT_WAV_SECONDS;
    let mut amplitude = DEFAULT_AMPLITUDE;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        let (name, inline_value) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value.to_string())),
            _ => (arg.as_str(), None),
        };
        match name {
            "--seconds" | "--duration" => {
                let value = match take_value(args, &mut index, inline_value, name) {
                    Ok(value) => value,
                    Err(message) => fail(&message),
                };
                match parse_positive_seconds(&value) {
                    Ok(parsed) => seconds = parsed as f32,
                    Err(message) => fail(&message),
                }
            }
            "--amplitude" => {
                let value = match take_value(args, &mut index, inline_value, name) {
                    Ok(value) => value,
                    Err(message) => fail(&message),
                };
                match parse_amplitude(&value) {
                    Ok(parsed) => amplitude = parsed,
                    Err(message) => fail(&message),
                }
            }
            other if other.starts_with("--") => fail(&format!("unknown argument '{other}'")),
            other => {
                if path.is_some() {
                    fail(&format!("unexpected extra argument '{other}'"));
                }
                path = Some(other.to_string());
            }
        }
        index += 1;
    }

    let path = path.unwrap_or_else(|| "a4.wav".to_string());
    let bytes = a4_wav_bytes(DEFAULT_SAMPLE_RATE, amplitude, seconds);
    match std::fs::write(&path, &bytes) {
        Ok(()) => {
            println!(
                "Wrote {} bytes of constant A4 (440 Hz, {:.1}s, {} Hz) to '{path}'.",
                bytes.len(),
                seconds,
                DEFAULT_SAMPLE_RATE
            );
            println!(
                "Play it into the virtual mic's sink with:  paplay --device={} {path}",
                VirtualMicConfig::default().sink_name
            );
            0
        }
        Err(error) => {
            eprintln!("Could not write '{path}': {error}");
            1
        }
    }
}

/// `--check` mode: one-shot report of everything the virtual microphone
/// needs. Exit 0 when `pactl` exists and a sound server answers,
/// 1 otherwise (mirroring the microphone UIs' `--check` convention).
fn run_check() -> i32 {
    let pactl = pactl_available();
    let paplay = paplay_available();
    let server = pactl && server_reachable();
    println!(
        "pactl:    {}",
        if pactl {
            "available"
        } else {
            "MISSING (sudo apt install pulseaudio-utils)"
        }
    );
    println!(
        "paplay:   {}",
        if paplay {
            "available"
        } else {
            "MISSING (sudo apt install pulseaudio-utils)"
        }
    );
    println!(
        "server:   {}",
        if server {
            "reachable (pactl info ok)"
        } else {
            "NOT reachable — start PipeWire/PulseAudio (`systemctl --user status pipewire pulseaudio`)"
        }
    );
    if server {
        let present = virtual_source_present(VirtualMicConfig::default().source_name.as_str());
        println!(
            "virtual microphone '{}': {}",
            VirtualMicConfig::default().description,
            if present {
                "present (already created — `--stop` removes it)"
            } else {
                "not loaded (run without --check to create it)"
            }
        );
        match default_source() {
            Ok(source) => println!("microphone `--listen` would relay by default: {source}"),
            Err(_) => println!("microphone `--listen` would relay by default: none detected"),
        }
    }
    println!(
        "tone:     constant A4 ({:.0} Hz sine, {} Hz, amplitude {:.2})",
        A4_FREQUENCY_HZ, DEFAULT_SAMPLE_RATE, DEFAULT_AMPLITUDE
    );
    if pactl && server {
        0
    } else {
        1
    }
}

/// `--stop` mode: unload a leftover virtual microphone created with the
/// default config (e.g. after the creating process was killed).
fn run_stop() -> i32 {
    if !pactl_available() {
        eprintln!("`pactl` is not available; nothing to unload through it.");
        return 1;
    }
    match unload_virtual_mic_modules(&VirtualMicConfig::default()) {
        Ok(ids) if ids.is_empty() => {
            println!("No virtual microphone modules were loaded; nothing to unload.");
            0
        }
        Ok(ids) => {
            println!("Unloaded virtual microphone module(s): {ids:?}");
            0
        }
        Err(error) => {
            eprintln!("Could not unload the virtual microphone: {error}");
            1
        }
    }
}

/// Whether `arg` is one of the default (virtual microphone) mode's play
/// flags, in `--flag value` or `--flag=value` form. The default mode has
/// no subcommand, so `a4_virtual_mic --duration 30` must route here too.
fn is_default_run_flag(arg: &str) -> bool {
    let name = arg.split('=').next().unwrap_or(arg);
    matches!(
        name,
        "--duration" | "--seconds" | "--amplitude" | "--listen" | "--mic" | "--source"
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        None => match parse_play_options(&[]) {
            Ok(options) => run_virtual(options),
            Err(message) => fail(&message),
        },
        Some("--run" | "run") => match parse_play_options(&args[1..]) {
            Ok(options) => run_virtual(options),
            Err(message) => fail(&message),
        },
        Some("listen") => match parse_play_options(&args[1..]) {
            Ok(mut options) => {
                options.listen = true;
                run_virtual(options)
            }
            Err(message) => fail(&message),
        },
        Some(first) if is_default_run_flag(first) => match parse_play_options(&args) {
            Ok(options) => run_virtual(options),
            Err(message) => fail(&message),
        },
        Some("speaker") => match parse_play_options(&args[1..]) {
            Ok(options) => run_speaker(options),
            Err(message) => fail(&message),
        },
        Some("wav") => run_wav(&args[1..]),
        Some("--check" | "check") => run_check(),
        Some("--stop" | "stop") => run_stop(),
        Some("--help" | "-h" | "help") => {
            println!("{}", usage());
            0
        }
        Some(other) => fail(&format!("unknown argument '{other}'")),
    };
    let _ = std::io::stdout().flush();
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_positive_seconds_accepts_only_positive_finite_numbers() {
        assert_eq!(parse_positive_seconds("2.5"), Ok(2.5));
        assert_eq!(parse_positive_seconds("10"), Ok(10.0));
        assert!(parse_positive_seconds("0").is_err());
        assert!(parse_positive_seconds("-1").is_err());
        assert!(parse_positive_seconds("abc").is_err());
        assert!(parse_positive_seconds("inf").is_err());
        assert!(parse_positive_seconds("NaN").is_err());
    }

    #[test]
    fn parse_amplitude_accepts_only_the_unit_range() {
        assert_eq!(parse_amplitude("0"), Ok(0.0));
        assert_eq!(parse_amplitude("0.5"), Ok(0.5));
        assert_eq!(parse_amplitude("1"), Ok(1.0));
        assert!(parse_amplitude("1.5").is_err());
        assert!(parse_amplitude("-0.1").is_err());
        assert!(parse_amplitude("NaN").is_err());
        assert!(parse_amplitude("loud").is_err());
    }

    #[test]
    fn parse_play_options_reads_duration_and_amplitude_forms() {
        let args: Vec<String> = ["--duration", "30", "--amplitude=0.25"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let options = parse_play_options(&args).expect("valid options");
        assert_eq!(options.duration, Some(Duration::from_secs(30)));
        assert_eq!(options.amplitude, 0.25);

        let args: Vec<String> = ["--seconds", "5"].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            parse_play_options(&args).expect("valid options").duration,
            Some(Duration::from_secs(5))
        );

        assert_eq!(
            parse_play_options(&[]).expect("defaults"),
            PlayOptions::default()
        );
    }

    #[test]
    fn parse_play_options_rejects_unknown_and_bad_values() {
        let unknown: Vec<String> = ["--bogus", "1"].iter().map(|s| s.to_string()).collect();
        assert!(parse_play_options(&unknown).is_err());
        let bad_duration: Vec<String> = ["--duration", "soon"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(parse_play_options(&bad_duration).is_err());
        let missing_value: Vec<String> = ["--duration"].iter().map(|s| s.to_string()).collect();
        assert!(parse_play_options(&missing_value).is_err());
        let bad_amplitude: Vec<String> = ["--amplitude=2"].iter().map(|s| s.to_string()).collect();
        assert!(parse_play_options(&bad_amplitude).is_err());
    }

    #[test]
    fn parse_play_options_reads_listen_and_mic_forms() {
        let args: Vec<String> = ["--listen"].iter().map(|s| s.to_string()).collect();
        let options = parse_play_options(&args).expect("listen flag");
        assert!(options.listen);
        assert_eq!(options.mic_source, None);

        let args: Vec<String> = ["--mic", "usb_mic", "--duration", "5"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let options = parse_play_options(&args).expect("mic flag");
        assert!(options.listen, "naming a microphone implies listening");
        assert_eq!(options.mic_source.as_deref(), Some("usb_mic"));

        let args: Vec<String> = ["--source=usb_mic"].iter().map(|s| s.to_string()).collect();
        let options = parse_play_options(&args).expect("--source alias");
        assert!(options.listen);
        assert_eq!(options.mic_source.as_deref(), Some("usb_mic"));

        // Defaults stay in tone mode with no microphone named.
        let options = PlayOptions::default();
        assert!(!options.listen);
        assert_eq!(options.mic_source, None);
    }

    #[test]
    fn parse_play_options_rejects_a_value_for_listen() {
        let args: Vec<String> = ["--listen=true"].iter().map(|s| s.to_string()).collect();
        assert!(parse_play_options(&args).is_err());
        let args: Vec<String> = ["--mic"].iter().map(|s| s.to_string()).collect();
        assert!(parse_play_options(&args).is_err());
    }

    #[test]
    fn default_run_flags_route_the_no_subcommand_mode() {
        for flag in ["--duration", "--seconds", "--amplitude"] {
            assert!(is_default_run_flag(flag), "{flag}");
            assert!(is_default_run_flag(&format!("{flag}=3")), "{flag}=3");
        }
        for flag in ["--listen", "--mic", "--source"] {
            assert!(is_default_run_flag(flag), "{flag}");
            assert!(
                is_default_run_flag(&format!("{flag}=usb_mic")),
                "{flag}=usb_mic"
            );
        }
        for other in ["--check", "--stop", "--help", "--bogus", "speaker", "wav"] {
            assert!(!is_default_run_flag(other), "{other}");
        }
    }

    #[test]
    fn usage_lists_every_mode() {
        let text = usage();
        for needle in [
            "speaker",
            "wav",
            "--check",
            "--stop",
            "--duration",
            "--listen",
            "--mic",
            "440",
        ] {
            assert!(text.contains(needle), "usage is missing '{needle}'");
        }
    }
}
