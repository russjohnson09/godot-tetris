//! `script-tools` binary.
//!
//! Subcommands mirror the bash scripts in `scripts/`:
//!
//! * `send-slack-message [MESSAGE]`  — `scripts/send-slack-message`
//! * `send-slack-file [OPTIONS] FILE...` — `scripts/send-slack-file`
//! * `openrouter-remaining` — remaining free requests (quota helper)
//! * `print-hours-til-midnight` — time helper from `opencode-common.sh`
//! * `run-opencode-safely CONFIG PROMPT ACTION` — `run_opencode_safely`
//!
//! The bash wrappers invoke `cargo run -- <subcommand>` (or the
//! built binary) so all bulk logic lives here, in Rust, with unit tests.

use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;

use script_tools::file;
use script_tools::git_helpers;
use script_tools::openrouter;
use script_tools::opencode::{self, RunConfig};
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
           print-hours-til-midnight\n\
           run-opencode-safely CONFIG PROMPT ACTION\n\
           setup-git-config\n\
           opencode-stats"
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

/// Resolve the thread timestamp from the state file (same layout as
/// the bash scripts: `${RUNNER_TEMP:-${TMPDIR:-/tmp}}/opencode-slack-<run>-<channel>.thread`).
fn thread_file_path(channel: &str) -> PathBuf {
    let state_dir = std::env::var("RUNNER_TEMP")
        .or_else(|_| std::env::var("TMPDIR"))
        .unwrap_or_else(|_| "/tmp".to_string());
    let run_id = std::env::var("GITHUB_RUN_ID").unwrap_or_else(|_| "local".to_string());
    if let Ok(p) = std::env::var("SLACK_THREAD_FILE") {
        return PathBuf::from(p);
    }
    PathBuf::from(state_dir).join(format!("opencode-slack-{}-{}.thread", run_id, channel))
}

fn read_thread_ts(channel: &str) -> Option<String> {
    let path = thread_file_path(channel);
    std::fs::read_to_string(&path).ok().filter(|s| !s.is_empty())
}

fn save_thread_ts(channel: &str, ts: &str) {
    let path = thread_file_path(channel);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("tmp");
    let _ = std::fs::write(&tmp, ts);
    let _ = std::fs::rename(&tmp, &path);
}

fn cmd_send_slack_message(args: &[String]) -> Result<(), String> {
    let token = require_env("SLACK_BOT_TOKEN")?;
    let channel = require_env("SLACK_CHANNEL_ID")?;
    let message = if !args.is_empty() {
        args.join(" ")
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).map_err(|e| e.to_string())?;
        buf.trim_end_matches('\n').to_string()
    };
    if message.is_empty() {
        exit_usage("Usage: send-slack-message MESSAGE (or pass a message on stdin)");
    }
    let thread_ts = read_thread_ts(&channel);
    let body = slack::post_message(&token, &channel, &message, thread_ts.as_deref())?;
    if thread_ts.is_none() {
        if let Some(ts) = slack::extract_ts(&body) {
            save_thread_ts(&channel, &ts);
        }
    }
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
        exit_usage("Usage: send-slack-file [--comment TEXT] [--title TITLE] [--thread-ts TS] FILE...");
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
                "Unsupported file type (want an image, video, or zip): {}",
                f.display()
            ));
        }
    }

    let thread_ts = match thread_ts {
        Some(t) => Some(t),
        None => read_thread_ts(&channel),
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
    // Only the number on stdout: the bash wrapper captures this to
    // decide between MODEL and SECONDARY_MODEL and sends the slack
    // notifications itself (same messages as the original script).
    println!("{}", remaining);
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
    // Mirrors the setup in opencode-implement.sh / opencode-review.sh:
    // safe.directory for CI checkouts, hooks path, then bot identity.
    let _ = git_helpers::mark_safe_directory();
    git_helpers::git(&["config", "core.hooksPath", ".githooks"])?;
    git_helpers::setup_git_config()
}

fn cmd_opencode_stats() -> Result<(), String> {
    let (prog, base) = opencode::opencode_command();
    for extra in [
        vec!["--help"],
        vec!["--version"],
        vec!["stats", "--help"],
    ] {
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: script-tools <COMMAND> [ARGS]");
        println!("  send-slack-message [MESSAGE]");
        println!("  send-slack-file [--comment TEXT] [--title TEXT] [--thread-ts TS] FILE...");
        println!("  openrouter-remaining");
        println!("  print-hours-til-midnight");
        println!("  run-opencode-safely CONFIG PROMPT ACTION");
        println!("  setup-git-config");
        println!("  opencode-stats");
        return ExitCode::from(2);
    }
    let cmd = args[1].as_str();
    let rest = &args[2..];
    let result: Result<i32, String> = match cmd {
        "send-slack-message" => cmd_send_slack_message(rest).map(|_| 0),
        "send-slack-file" => cmd_send_slack_file(rest).map(|_| 0),
        "openrouter-remaining" => cmd_openrouter_remaining().map(|_| 0),
        "print-hours-til-midnight" => cmd_print_hours_til_midnight().map(|_| 0),
        "run-opencode-safely" => cmd_run_opencode_safely(rest),
        "setup-git-config" => cmd_setup_git_config().map(|_| 0),
        "opencode-stats" => cmd_opencode_stats().map(|_| 0),
        "--help" | "-h" | "help" => {
            usage()
        }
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
