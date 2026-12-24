//! `script-tools` binary.
//!
//! Subcommands mirror the bash scripts in `scripts/`:
//!
//! * `send-slack-message [MESSAGE]`  — `scripts/send-slack-message`
//! * `send-slack-file [OPTIONS] FILE...` — `scripts/send-slack-file`
//! * `openrouter-remaining` — remaining free requests (quota helper)
//! * `openrouter-key-usage` — current key usage counters (cost helper)
//! * `openrouter-hypothetical-cost [BEFORE.json AFTER.json]` — hypothetical paid cost
//! * `print-hours-til-midnight` — time helper from `opencode-common.sh`
//! * `run-opencode-safely CONFIG PROMPT ACTION` — `run_opencode_safely`
//! * `setup-git-config` — git setup helper
//! * `opencode-stats` — print opencode stats
//! * `pretty-json [FILE...]` — format JSON files (or stdin) with indentation
//! * `ogg-to-wav [--output OUT.wav] [--trim-silence] FILE.ogg...` —
//!   decode Ogg Vorbis to 16-bit PCM WAV for Godot sound effects;
//!   `--trim-silence` (with optional `--trim-threshold-db`,
//!   `--trim-preroll-ms`, `--trim-tail-ms`) removes leading and
//!   trailing silence so one-shot SFX start on the transient
//!
//! The bash wrappers invoke `cargo run -- <subcommand>` (or the
//! built binary) so all bulk logic lives here, in Rust, with unit tests.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use script_tools::audio;
use script_tools::file;
use script_tools::git_helpers;
use script_tools::hypothetical;
use script_tools::opencode::{self, RunConfig};
use script_tools::openrouter;
use script_tools::slack;
use script_tools::time;

fn usage() -> ! {
    eprintln!(
        "Usage: script-tools <COMMAND> [ARGS]\n\
         \n\
         Commands:\n\
           send-slack-message [MESSAGE]\n\
           send-slack-file [--comment TEXT] [--title TEXT] [--thread-ts TS] FILE...\n\
           openrouter-remaining\n\
           openrouter-key-usage\n\
           openrouter-hypothetical-cost [BEFORE_JSON AFTER_JSON]\n\
           print-hours-til-midnight\n\
           run-opencode-safely CONFIG PROMPT ACTION\n\
           setup-git-config\n\
           opencode-stats\n\
           pretty-json [FILE...]\n\
           ogg-to-wav [--output OUT.wav] [--trim-silence] FILE.ogg..."
    );
    std::process::exit(2);
}

fn require_env(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("{} is not set", name))
}

/// Usage/validation errors exit 2, like the bash originals.
fn exit_usage(message: &str) -> ! {
    eprintln!("{}", message);
    eprintln!("Usage: script-tools <COMMAND> [ARGS] (see --help)");
    std::process::exit(2);
}

fn cmd_send_slack_message(args: &[String]) -> Result<(), String> {
    let token = require_env("SLACK_BOT_TOKEN")?;
    let channel = require_env("SLACK_CHANNEL_ID")?;
    let message = if !args.is_empty() {
        args.join(" ")
    } else {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| e.to_string())?;
        buf.trim_end_matches('\n').to_string()
    };
    if message.is_empty() {
        exit_usage("Usage: send-slack-message MESSAGE (or pass a message on stdin)");
    }
    // Passing no thread_ts lets `post_message` use (and, on the first
    // call, populate) the session thread for this channel, so repeat
    // invocations keep landing in the same Slack thread.
    slack::post_message(&token, &channel, &message, None)?;
    Ok(())
}

fn cmd_send_slack_file(args: &[String]) -> Result<(), String> {
    let token = require_env("SLACK_BOT_TOKEN")?;
    let channel = require_env("SLACK_CHANNEL_ID")?;

    let mut comment: Option<String> = None;
    let mut title: Option<String> = None;
    let mut thread_ts: Option<String> = None;
    let mut files: Vec<PathBuf> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            i += 1;
            while i < args.len() {
                files.push(PathBuf::from(&args[i]));
                i += 1;
            }
            break;
        } else if a == "--comment" {
            i += 1;
            comment = args.get(i).cloned();
        } else if let Some(v) = a.strip_prefix("--comment=") {
            comment = Some(v.to_string());
        } else if a == "--title" {
            i += 1;
            title = args.get(i).cloned();
        } else if let Some(v) = a.strip_prefix("--title=") {
            title = Some(v.to_string());
        } else if a == "--thread-ts" {
            i += 1;
            thread_ts = args.get(i).cloned();
        } else if let Some(v) = a.strip_prefix("--thread-ts=") {
            thread_ts = Some(v.to_string());
        } else if a.starts_with('-') {
            exit_usage(&format!("Unknown option: {}", a));
        } else {
            files.push(PathBuf::from(a));
        }
        i += 1;
    }

    if files.is_empty() {
        exit_usage(
            "Usage: send-slack-file [--comment TEXT] [--title TITLE] [--thread-ts TS] FILE...",
        );
    }
    if title.is_some() && files.len() > 1 {
        exit_usage("--title can only be used with a single file");
    }
    for f in &files {
        if !f.is_file() {
            exit_usage(&format!("Not a regular file: {}", f.display()));
        }
        if !file::is_supported_file(f) {
            exit_usage(&format!(
                "Unsupported file type (want an image, video, zip, or text (.txt) file): {}",
                f.display()
            ));
        }
    }

    let thread_ts = match thread_ts {
        Some(t) => Some(t),
        None => slack::read_thread_ts(&channel),
    };

    let mut uploads: Vec<(String, String)> = Vec::new();
    for f in &files {
        let filename = file::basename_string(f);
        let file_title = title.clone().unwrap_or_else(|| filename.clone());
        let length = slack::file_length(f)?;
        let (upload_url, file_id) = slack::get_upload_url(&token, &filename, length)?;
        slack::upload_file_bytes(&upload_url, f)?;
        uploads.push((file_id, file_title));
    }

    slack::complete_upload(
        &token,
        &channel,
        comment.as_deref(),
        thread_ts.as_deref(),
        &uploads,
    )?;
    Ok(())
}

fn cmd_openrouter_remaining() -> Result<(), String> {
    let api_key = require_env("OPENROUTER_API_KEY")?;
    let remaining = openrouter::check_quota(&api_key)?;
    println!("{}", remaining);
    Ok(())
}

fn cmd_openrouter_key_usage() -> Result<(), String> {
    let api_key = require_env("OPENROUTER_API_KEY")?;
    let snap = openrouter::fetch_key_snapshot(&api_key)?;
    // One `key=value` per line; `run_opencode_safely` snapshots the
    // same counters around a run and reports their delta as the
    // run's actual cost (see docs/OPENROUTER_SESSION_COST.MD).
    println!(
        "remaining={}",
        snap.remaining
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unknown".to_string())
    );
    println!(
        "usage={}",
        snap.usage
            .map(|v| format!("{:.6}", v))
            .unwrap_or_else(|| "unknown".to_string())
    );
    println!(
        "byok_usage={}",
        snap.byok_usage
            .map(|v| format!("{:.6}", v))
            .unwrap_or_else(|| "unknown".to_string())
    );
    Ok(())
}

fn load_stats_file(path: &str) -> Result<Vec<hypothetical::ModelUsage>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("could not read {}: {}", path, e))?;
    hypothetical::parse_stats_json(&text)
        .ok_or_else(|| format!("no models array in stats JSON {}", path))
}

fn cmd_openrouter_hypothetical_cost(args: &[String]) -> Result<(), String> {
    // With no args, price the lifetime totals recorded by
    // `opencode stats --all --json` (useful locally); with
    // BEFORE/AFTER stats-JSON files, price only the delta —
    // which is what `run-opencode-safely` snapshots around a run
    // and reports to Slack. See docs/OPENROUTER_HYPOTHETICAL_COST.MD.
    let usages = match args.len() {
        0 => {
            let text = opencode::opencode_stats_json_output()?;
            hypothetical::parse_stats_json(&text)
                .ok_or_else(|| "no models array in opencode stats output".to_string())?
        }
        2 => {
            let before = load_stats_file(&args[0])?;
            let after = load_stats_file(&args[1])?;
            hypothetical::diff_model_usage(&before, &after)
        }
        _ => exit_usage("Usage: openrouter-hypothetical-cost [BEFORE_JSON AFTER_JSON]"),
    };
    let catalog = hypothetical::fetch_pricing_catalog()?;
    let report = hypothetical::estimate_cost(&usages, &catalog, &hypothetical::reference_model());
    println!("{}", hypothetical::format_full_report(&report));
    Ok(())
}

fn cmd_print_hours_til_midnight() -> Result<(), String> {
    let (hours, minutes) = time::current_hours_til_midnight();
    opencode::notify(&format!("Hours until reset {}", hours));
    opencode::notify(&format!("Minutes until reset {}", minutes));
    Ok(())
}

fn cmd_run_opencode_safely(args: &[String]) -> Result<i32, String> {
    if args.len() < 3 {
        exit_usage("Usage: run-opencode-safely CONFIG PROMPT ACTION");
    }
    let cfg = RunConfig::new(&args[0], &args[1], &args[2]);
    // A shorter initial sleep can be requested for tests / local runs.
    let cfg = if let Ok(s) = std::env::var("OPENCODE_RETRY_SLEEP_SECS") {
        let mut c = cfg;
        if let Ok(v) = s.parse::<u64>() {
            c.initial_sleep_secs = v;
        }
        c
    } else {
        cfg
    };
    Ok(opencode::run_opencode_safely(&cfg))
}

fn cmd_setup_git_config() -> Result<(), String> {
    // Mirrors the setup in opencode-review.sh:
    // safe.directory for CI checkouts, hooks path, then bot identity.
    let _ = git_helpers::mark_safe_directory();
    git_helpers::git(&["config", "core.hooksPath", ".githooks"])?;
    git_helpers::setup_git_config()
}

fn cmd_opencode_stats() -> Result<(), String> {
    let (prog, base) = opencode::opencode_command();
    for extra in [vec!["--help"], vec!["--version"], vec!["stats", "--help"]] {
        let mut args = base.clone();
        args.extend(extra.iter().map(|s| s.to_string()));
        println!("$ {} {}", prog, args.join(" "));
        let _ = std::process::Command::new(&prog).args(&args).status();
    }
    let out = opencode::opencode_stats_output()?;
    println!("start stats");
    println!("{}", out);
    opencode::notify(&out);
    Ok(())
}

fn cmd_pretty_json() -> Result<(), String> {
    // Read all of stdin
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| format!("failed to read stdin: {}", e))?;

    // Format using jq
    let mut child = Command::new("jq")
        .args(["."])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn jq: {}", e))?;
    if let Some(ref mut stdin) = child.stdin {
        stdin
            .write_all(buf.as_bytes())
            .map_err(|e| format!("failed to write to jq stdin: {}", e))?;
    }
    let output_result = child
        .wait_with_output()
        .map_err(|e| format!("failed to wait jq: {}", e))?;
    if !output_result.status.success() {
        let stderr = String::from_utf8_lossy(&output_result.stderr).into_owned();
        return Err(format!(
            "jq failed with status {}: {}",
            output_result.status,
            stderr.trim()
        ));
    }
    // Print the formatted JSON to stdout
    std::io::stdout()
        .write_all(&output_result.stdout)
        .map_err(|e| format!("failed to write to stdout: {}", e))?;
    Ok(())
}

fn cmd_ogg_to_wav(args: &[String]) -> Result<(), String> {
    let mut output: Option<PathBuf> = None;
    let mut inputs: Vec<PathBuf> = Vec::new();
    let mut trim = audio::TrimConfig::default();
    let mut trim_enabled = false;

    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            i += 1;
            while i < args.len() {
                inputs.push(PathBuf::from(&args[i]));
                i += 1;
            }
            break;
        } else if a == "--output" {
            i += 1;
            output = args.get(i).map(PathBuf::from);
        } else if let Some(v) = a.strip_prefix("--output=") {
            output = Some(PathBuf::from(v));
        } else if a == "--trim-silence" {
            trim_enabled = true;
        } else if let Some(v) = a.strip_prefix("--trim-threshold-db=") {
            trim.threshold_db = v
                .parse()
                .map_err(|_| format!("invalid --trim-threshold-db value: {}", v))?;
            trim_enabled = true;
        } else if let Some(v) = a.strip_prefix("--trim-preroll-ms=") {
            trim.preroll_ms = v
                .parse()
                .map_err(|_| format!("invalid --trim-preroll-ms value: {}", v))?;
            trim_enabled = true;
        } else if let Some(v) = a.strip_prefix("--trim-tail-ms=") {
            trim.tail_ms = v
                .parse()
                .map_err(|_| format!("invalid --trim-tail-ms value: {}", v))?;
            trim_enabled = true;
        } else if a.starts_with('-') {
            exit_usage(&format!("Unknown option: {}", a));
        } else {
            inputs.push(PathBuf::from(a));
        }
        i += 1;
    }

    if inputs.is_empty() {
        exit_usage(
            "Usage: ogg-to-wav [--output OUT.wav] [--trim-silence] [--trim-threshold-db DB] [--trim-preroll-ms MS] [--trim-tail-ms MS] FILE.ogg...",
        );
    }
    if output.is_some() && inputs.len() > 1 {
        exit_usage("--output can only be used with a single input");
    }

    for input in &inputs {
        let out = output.clone().unwrap_or_else(|| audio::wav_path_for(input));
        if trim_enabled {
            audio::convert_ogg_to_wav_trimmed(input, &out, &trim)?;
        } else {
            audio::convert_ogg_to_wav(input, &out)?;
        }
        println!("{} -> {}", input.display(), out.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: script-tools <COMMAND> [ARGS]");
        println!("  send-slack-message [MESSAGE]");
        println!("  send-slack-file [--comment TEXT] [--title TEXT] [--thread-ts TS] FILE...");
        println!("  openrouter-remaining");
        println!("  openrouter-key-usage");
        println!("  openrouter-hypothetical-cost [BEFORE_JSON AFTER_JSON]");
        println!("  print-hours-til-midnight");
        println!("  run-opencode-safely CONFIG PROMPT ACTION");
        println!("  setup-git-config");
        println!("  opencode-stats");
        println!("  pretty-json");
        println!("  ogg-to-wav [--output OUT.wav] [--trim-silence] FILE.ogg...");
        return ExitCode::from(2);
    }
    let cmd = args[1].as_str();
    let rest = &args[2..];
    let result: Result<i32, String> = match cmd {
        "send-slack-message" => cmd_send_slack_message(rest).map(|_| 0),
        "send-slack-file" => cmd_send_slack_file(rest).map(|_| 0),
        "openrouter-remaining" => cmd_openrouter_remaining().map(|_| 0),
        "openrouter-key-usage" => cmd_openrouter_key_usage().map(|_| 0),
        "openrouter-hypothetical-cost" => cmd_openrouter_hypothetical_cost(rest).map(|_| 0),
        "print-hours-til-midnight" => cmd_print_hours_til_midnight().map(|_| 0),
        "run-opencode-safely" => cmd_run_opencode_safely(rest),
        "setup-git-config" => cmd_setup_git_config().map(|_| 0),
        "opencode-stats" => cmd_opencode_stats().map(|_| 0),
        "pretty-json" => cmd_pretty_json().map(|_| 0),
        "ogg-to-wav" => cmd_ogg_to_wav(rest).map(|_| 0),
        "--help" | "-h" | "help" => usage(),
        _ => {
            eprintln!("Unknown command: {}", cmd);
            usage()
        }
    };
    match result {
        Ok(code) => ExitCode::from(code as u8),
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::from(1)
        }
    }
}
