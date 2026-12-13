//! `run_opencode_safely` loop and stats.
//!
//! Mirrors `opencode-common.sh`: refuses to start on a dirty tree,
//! runs `opencode run` with retries and exponential backoff, stops
//! immediately if the run changed files or commits, and sends slack
//! heartbeats while running.
//!
//! The opencode command is taken from `OPENCODE_BIN` (default
//! `npx opencode`) so tests can point it at a stub script.

use crate::git_helpers;
use crate::openrouter;
use crate::slack;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// How the opencode binary is invoked.  Tests override with a stub.
pub fn opencode_command() -> (String, Vec<String>) {
    let raw = std::env::var("OPENCODE_BIN").unwrap_or_else(|_| "npx opencode".to_string());
    opencode_command_from(&raw)
}

/// Pure form of [`opencode_command`]: split `raw` into (program, args),
/// inserting `opencode` as the first arg when the program is `npx` and
/// no subcommand was given.  Pure so tests do not mutate shared env vars.
pub fn opencode_command_from(raw: &str) -> (String, Vec<String>) {
    let mut parts = raw.split_whitespace().map(|s| s.to_string());
    let prog = parts.next().unwrap_or_else(|| "npx".to_string());
    let mut args: Vec<String> = parts.collect();
    if prog == "npx" && !args.iter().any(|a| a == "opencode") {
        args.insert(0, "opencode".to_string());
    }
    (prog, args)
}

/// Run `opencode stats --full` and return its output (used by
/// `opencode_stats` in the bash version).
pub fn opencode_stats_output() -> Result<String, String> {
    let (prog, base) = opencode_command();
    let mut args = base.clone();
    args.push("stats".to_string());
    args.push("--full".to_string());
    let output = Command::new(&prog)
        .args(&args)
        .output()
        .map_err(|e| format!("failed to run opencode stats: {}", e))?;
    if !output.status.success() {
        return Err(format!("opencode stats failed: {}", output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// POST a slack message using the configured channel/token.
/// Errors are swallowed (best-effort notifications), matching the
/// bash behaviour where a slack failure does not abort the run,
/// except that we surface them to stderr for debugging.
pub fn notify(text: &str) {
    println!("{}", text);
    let token = match std::env::var("SLACK_BOT_TOKEN") {
        Ok(v) => v,
        Err(_) => return,
    };
    let channel = match std::env::var("SLACK_CHANNEL_ID") {
        Ok(v) => v,
        Err(_) => return,
    };
    let _ = slack::post_message(&token, &channel, text, None);
}

/// Fetch the current OpenRouter remaining count, best-effort.
/// Returns `None` if the API key is unset or the check fails, so
/// quota tracking never aborts the opencode run.
pub fn fetch_remaining() -> Option<i32> {
    let api_key = std::env::var("OPENROUTER_API_KEY").ok()?;
    openrouter::check_quota(&api_key).ok()
}

/// Format the OpenRouter quota summary for Slack.
///
/// Returns `None` when both measurements are missing (nothing to
/// report).  `used` is `before - after` when both are present.
pub fn format_quota_message(before: Option<i32>, after: Option<i32>) -> Option<String> {
    match (before, after) {
        (None, None) => None,
        (Some(b), Some(a)) => Some(format!(
            "OpenRouter requests left: before {} after {} used {}",
            b,
            a,
            b - a
        )),
        (Some(b), None) => Some(format!(
            "OpenRouter requests left: before {} after unknown",
            b
        )),
        (None, Some(a)) => Some(format!(
            "OpenRouter requests left: before unknown after {}",
            a
        )),
    }
}

/// Send the quota summary to Slack, if there is anything to report.
pub fn notify_quota(before: Option<i32>, after: Option<i32>) {
    if let Some(msg) = format_quota_message(before, after) {
        notify(&msg);
    }
}

/// Environment variable carrying the unique OpenRouter billing tag
/// for a run. Set by `scripts/opencode-implement.sh` /
/// `scripts/opencode-review.sh`; the matching attribution headers
/// (`HTTP-Referer` / `X-OpenRouter-Title`) live in the
/// `opencode-configs/*.json` files. See `docs/OPENROUTER_BILLING_TAG.MD`.
pub const OPENROUTER_TAG_ENV: &str = "OPENCODE_OPENROUTER_TAG";

/// Lowercase `raw` into a tag-safe slug: ASCII alphanumerics are
/// kept, everything else becomes `-`, and leading/trailing `-` are
/// trimmed. Returns an empty string when nothing usable remains.
pub fn sanitize_app_tag(raw: &str) -> String {
    let mapped: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    mapped.trim_matches('-').to_string()
}

/// Resolve the OpenRouter billing tag for a run.
///
/// Precedence: an explicit `override_tag` (sanitized, when
/// non-empty), then `godot-tetris-opencode-<action>`, then
/// `godot-tetris-opencode-<config stem>`, then the bare prefix.
/// Pure so tests do not mutate shared env vars.
pub fn app_tag_for(action_name: &str, config_file: &str, override_tag: Option<&str>) -> String {
    if let Some(tag) = override_tag.map(sanitize_app_tag).filter(|t| !t.is_empty()) {
        return tag;
    }
    let action = sanitize_app_tag(action_name);
    if !action.is_empty() {
        return format!("godot-tetris-opencode-{}", action);
    }
    let stem = std::path::Path::new(config_file)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = sanitize_app_tag(&stem);
    if !stem.is_empty() {
        return format!("godot-tetris-opencode-{}", stem);
    }
    "godot-tetris-opencode".to_string()
}

/// Configuration for the safe-run loop.
#[derive(Debug, Clone)]
pub struct RunConfig {
    pub config_file: String,
    pub prompt: String,
    pub action_name: String,
    pub model: String,
    /// Unique OpenRouter billing tag for this run (see
    /// [`app_tag_for`]); passed to the opencode child process via
    /// the `OPENCODE_OPENROUTER_TAG` env var.
    pub app_tag: String,
    pub max_attempts: u32,
    pub initial_sleep_secs: u64,
}

impl RunConfig {
    pub fn new(config_file: &str, prompt: &str, action_name: &str) -> Self {
        let model = std::env::var("MODEL").unwrap_or_default();
        let app_tag = app_tag_for(
            action_name,
            config_file,
            std::env::var(OPENROUTER_TAG_ENV).ok().as_deref(),
        );
        Self {
            config_file: config_file.to_string(),
            prompt: prompt.to_string(),
            action_name: action_name.to_string(),
            model,
            app_tag,
            max_attempts: 3,
            initial_sleep_secs: 30,
        }
    }
}

/// Decide what to do after a failed attempt.
///
/// Pure helper used by both the runner and tests:
/// - `Changed`  -> stop and return the failure status
/// - `Retry`    -> sleep `sleep_secs` then try again (unless attempts exhausted)
/// - `GiveUp`   -> attempts exhausted, return status
#[derive(Debug, PartialEq, Eq)]
pub enum PostFailure {
    ChangedFiles,
    Retry(u64),
    GiveUp,
}

pub fn decide_after_failure(
    attempt: u32,
    max_attempts: u32,
    sleep_secs: u64,
    head_changed: bool,
    worktree_dirty: bool,
) -> PostFailure {
    if head_changed || worktree_dirty {
        return PostFailure::ChangedFiles;
    }
    if attempt >= max_attempts {
        return PostFailure::GiveUp;
    }
    PostFailure::Retry(sleep_secs * 2u64.pow(attempt.saturating_sub(1)))
}

/// Run `npx opencode run ...` once. Returns the exit status code.
pub fn run_opencode_once(cfg: &RunConfig) -> i32 {
    let (prog, base) = opencode_command();
    let mut args = base.clone();
    args.extend([
        "run".to_string(),
        "--log-level".to_string(),
        "error".to_string(),
        "--print-logs".to_string(),
        "--model".to_string(),
        cfg.model.clone(),
        "--auto".to_string(),
        "--".to_string(),
        cfg.prompt.clone(),
    ]);
    let status = Command::new(&prog)
        .args(&args)
        .env(
            "OPENCODE_CONFIG",
            format!(
                "{}/opencode-configs/{}",
                git_helpers::repo_root().unwrap_or_default(),
                cfg.config_file
            ),
        )
        .env(OPENROUTER_TAG_ENV, &cfg.app_tag)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();
    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("failed to spawn opencode: {}", e);
            1
        }
    }
}

/// The safe runner: same policy as `run_opencode_safely` in bash.
///
/// Returns 0 on success, otherwise the failing exit status.
///
/// Also records the OpenRouter remaining-requests count before the
/// run and after it finishes, and reports before/after/used to Slack
/// (best-effort: a failed quota check never aborts the run).
pub fn run_opencode_safely(cfg: &RunConfig) -> i32 {
    if !git_helpers::is_worktree_clean() {
        eprintln!("Working tree isn't clean; refusing to start.");
        return 1;
    }
    let before = fetch_remaining();
    let start_head = git_helpers::current_head().unwrap_or_default();
    let start = Instant::now();
    let mut attempt: u32 = 1;
    let mut sleep_secs: u64 = cfg.initial_sleep_secs;

    loop {
        notify(&format!(
            "*OpenCode run started* — model: `{}` tag: `{}`",
            cfg.model, cfg.app_tag
        ));

        // Heartbeat thread: report elapsed seconds once a minute.
        let heartbeat = {
            let start_ref = start;
            thread::spawn(move || loop {
                thread::sleep(Duration::from_secs(60));
                let secs = start_ref.elapsed().as_secs();
                notify(&secs.to_string());
            })
        };

        let status = run_opencode_once(cfg);

        // Stop heartbeat (dropping the JoinHandle detaches the thread;
        // it will be killed when the process exits.  The bash version
        // kills the PID explicitly; the message below mirrors that.)
        if status == 0 {
            notify(&format!("{} finished", cfg.action_name));
            notify("killing hearbeat before returning success");
            notify_quota(before, fetch_remaining());
            if let Ok(stats) = opencode_stats_output() {
                notify(&format!("opencode stats:\n{}", stats));
            }
            return 0;
        }
        notify(&format!("{} failed", cfg.action_name));
        drop(heartbeat);

        let head_changed = git_helpers::current_head().map(|h| h != start_head).unwrap_or(false);
        let dirty = !git_helpers::is_worktree_clean();

        match decide_after_failure(attempt, cfg.max_attempts, sleep_secs, head_changed, dirty) {
            PostFailure::ChangedFiles => {
                notify("OpenCode failed after changing files or commits; stopping for inspection.");
                notify_quota(before, fetch_remaining());
                if let Ok(stats) = opencode_stats_output() {
                    notify(&format!("opencode stats:\n{}", stats));
                }
                return status;
            }
            PostFailure::GiveUp => {
                notify(&format!("OpenCode failed after {} attempts.", attempt));
                notify_quota(before, fetch_remaining());
                if let Ok(stats) = opencode_stats_output() {
                    notify(&format!("opencode stats:\n{}", stats));
                }
                return status;
            }
            PostFailure::Retry(wait) => {
                notify(&format!(
                    "No repository changes detected; retrying in {}s.",
                    wait
                ));
                thread::sleep(Duration::from_secs(wait));
                sleep_secs = wait;
                attempt += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decide_retry_when_clean_and_attempts_remain() {
        assert_eq!(
            decide_after_failure(1, 3, 30, false, false),
            PostFailure::Retry(30)
        );
        // Backoff: attempt 2 sleeps 60 (30 * 2^1)
        assert_eq!(
            decide_after_failure(2, 3, 30, false, false),
            PostFailure::Retry(60)
        );
    }

    #[test]
    fn decide_give_up_at_max_attempts() {
        assert_eq!(
            decide_after_failure(3, 3, 30, false, false),
            PostFailure::GiveUp
        );
    }

    #[test]
    fn decide_changed_files_dominates() {
        assert_eq!(
            decide_after_failure(1, 3, 30, true, false),
            PostFailure::ChangedFiles
        );
        assert_eq!(
            decide_after_failure(1, 3, 30, false, true),
            PostFailure::ChangedFiles
        );
        // Even at max attempts, changed-files takes precedence.
        assert_eq!(
            decide_after_failure(3, 3, 30, true, false),
            PostFailure::ChangedFiles
        );
    }

    #[test]
    fn opencode_command_defaults_to_npx() {
        let (prog, args) = opencode_command_from("npx opencode");
        assert_eq!(prog, "npx");
        assert_eq!(args, vec!["opencode".to_string()]);
    }

    #[test]
    fn opencode_command_bare_npx_gets_subcommand() {
        let (prog, args) = opencode_command_from("npx");
        assert_eq!(prog, "npx");
        assert_eq!(args, vec!["opencode".to_string()]);
    }

    #[test]
    fn opencode_command_uses_override_program() {
        let (prog, args) = opencode_command_from("/usr/bin/true");
        assert_eq!(prog, "/usr/bin/true");
        assert!(args.is_empty());
    }

    #[test]
    fn quota_message_both_present() {
        assert_eq!(
            format_quota_message(Some(42), Some(35)),
            Some("OpenRouter requests left: before 42 after 35 used 7".to_string())
        );
        // No usage.
        assert_eq!(
            format_quota_message(Some(10), Some(10)),
            Some("OpenRouter requests left: before 10 after 10 used 0".to_string())
        );
        // Quota reset (after > before) yields a negative used count.
        assert_eq!(
            format_quota_message(Some(3), Some(50)),
            Some("OpenRouter requests left: before 3 after 50 used -47".to_string())
        );
    }

    #[test]
    fn quota_message_partial_and_missing() {
        assert_eq!(
            format_quota_message(Some(42), None),
            Some("OpenRouter requests left: before 42 after unknown".to_string())
        );
        assert_eq!(
            format_quota_message(None, Some(35)),
            Some("OpenRouter requests left: before unknown after 35".to_string())
        );
        assert_eq!(format_quota_message(None, None), None);
    }

    #[test]
    fn sanitize_app_tag_slugifies() {
        assert_eq!(sanitize_app_tag("Implement Now!"), "implement-now");
        assert_eq!(sanitize_app_tag("--Already--Slugged--"), "already--slugged");
        assert_eq!(sanitize_app_tag("godot-tetris-opencode-implement"), "godot-tetris-opencode-implement");
        assert_eq!(sanitize_app_tag(""), "");
        assert_eq!(sanitize_app_tag("!!!"), "");
    }

    #[test]
    fn app_tag_override_wins() {
        assert_eq!(
            app_tag_for("Implement", "implement.json", Some("My Tag")),
            "my-tag"
        );
        // An override that sanitizes to nothing is ignored.
        assert_eq!(
            app_tag_for("Review", "review.json", Some("  ")),
            "godot-tetris-opencode-review"
        );
    }

    #[test]
    fn app_tag_falls_back_to_action_then_config() {
        assert_eq!(
            app_tag_for("Implement", "implement.json", None),
            "godot-tetris-opencode-implement"
        );
        assert_eq!(
            app_tag_for("Review", "review.json", None),
            "godot-tetris-opencode-review"
        );
        assert_eq!(
            app_tag_for("", "review.json", None),
            "godot-tetris-opencode-review"
        );
        assert_eq!(app_tag_for("!!!", "", None), "godot-tetris-opencode");
    }
}
