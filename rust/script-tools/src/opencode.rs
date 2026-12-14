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
use crate::hypothetical;
use crate::openrouter::{self, KeySnapshot};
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

/// Run `opencode stats --all --json --models` and return its raw
/// output. `--all` makes the totals cumulative (monotonic), so a
/// before/after diff around a run isolates that run's token use;
/// the JSON form carries exact per-model integers (unlike the
/// humanized text output).
pub fn opencode_stats_json_output() -> Result<String, String> {
    let (prog, base) = opencode_command();
    let mut args = base.clone();
    args.extend([
        "stats".to_string(),
        "--all".to_string(),
        "--json".to_string(),
        "--models".to_string(),
    ]);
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
    fetch_snapshot().and_then(|s| s.remaining)
}

/// Fetch a full key snapshot (remaining + all-time usage counters),
/// best-effort.  Returns `None` if the API key is unset or the check
/// fails, so cost/quota reporting never aborts the opencode run.
pub fn fetch_snapshot() -> Option<KeySnapshot> {
    let api_key = std::env::var("OPENROUTER_API_KEY").ok()?;
    openrouter::fetch_key_snapshot(&api_key).ok()
}

/// Env var: how many post-run snapshots to take at most while waiting
/// for OpenRouter to settle the run's final usage (default 3).
pub const COST_SETTLE_ATTEMPTS_ENV: &str = "OPENROUTER_COST_SETTLE_ATTEMPTS";
/// Env var: seconds to wait between settled-cost polls (default 5).
pub const COST_SETTLE_SECS_ENV: &str = "OPENROUTER_COST_SETTLE_SECS";

/// Parse settle-poll settings from raw env values.  Pure so tests do
/// not mutate shared env vars.  Attempts are clamped to `1..=6` and
/// the wait to `0..=60` seconds so a typo cannot stall a run for
/// long; unparsable/empty values fall back to the defaults.
pub fn parse_settle_config(attempts: Option<&str>, secs: Option<&str>) -> (usize, u64) {
    let parse = |raw: Option<&str>, default: u64| {
        raw.and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(default)
    };
    let attempts = parse(attempts, 3).clamp(1, 6) as usize;
    let secs = parse(secs, 5).min(60);
    (attempts, secs)
}

/// Whether two consecutive post-run snapshots agree on cost, i.e.
/// OpenRouter has stopped recording new usage for the finished run.
pub fn cost_settled(prev: &KeySnapshot, next: &KeySnapshot) -> bool {
    // Nothing to settle when OpenRouter reported no usage counters.
    if prev.usage.is_none() && prev.byok_usage.is_none() {
        return true;
    }
    prev.usage == next.usage && prev.byok_usage == next.byok_usage
}

/// Fetch the post-run snapshot, polling until the usage counters
/// stop changing (OpenRouter can lag recording the final generations
/// of a run) or the settle attempts run out — the last snapshot wins
/// either way.  Best-effort, like [`fetch_snapshot`].
pub fn fetch_settled_snapshot() -> Option<KeySnapshot> {
    let (attempts, secs) = parse_settle_config(
        std::env::var(COST_SETTLE_ATTEMPTS_ENV).ok().as_deref(),
        std::env::var(COST_SETTLE_SECS_ENV).ok().as_deref(),
    );
    let mut prev = fetch_snapshot()?;
    for _ in 1..attempts {
        if prev.usage.is_none() && prev.byok_usage.is_none() {
            break;
        }
        if secs > 0 {
            thread::sleep(Duration::from_secs(secs));
        }
        let next = match fetch_snapshot() {
            Some(s) => s,
            None => break,
        };
        let settled = cost_settled(&prev, &next);
        prev = next;
        if settled {
            break;
        }
    }
    Some(prev)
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

/// Format the actual-cost summary for Slack from before/after key
/// snapshots (`GET /api/v1/key` all-time `usage` deltas — see
/// [`openrouter::session_cost`] and `docs/OPENROUTER_SESSION_COST.MD`).
///
/// Amounts are USD with 6 decimal places (a single free-model run
/// legitimately reports `$0.000000` billed while the quota message
/// alongside it shows how many free requests it used).
/// Returns `None` when neither snapshot reported a usage counter.
pub fn format_cost_message(
    before: Option<&KeySnapshot>,
    after: Option<&KeySnapshot>,
) -> Option<String> {
    let fmt = |v: f64| format!("${:.6}", v);
    match (before, after) {
        (Some(b), Some(a)) => match openrouter::session_cost(b, a) {
            Some(cost) => Some(format!(
                "OpenRouter actual cost this run: {} credit + {} BYOK = {} total \
                 (key usage {} -> {}, byok usage {} -> {})",
                fmt(cost.credit_usd),
                fmt(cost.byok_usd),
                fmt(cost.total_usd),
                fmt(b.usage.unwrap_or(0.0)),
                fmt(a.usage.unwrap_or(0.0)),
                fmt(b.byok_usage.unwrap_or(0.0)),
                fmt(a.byok_usage.unwrap_or(0.0)),
            )),
            None if b.usage.is_none() && a.usage.is_none() => None,
            None => Some(format!(
                "OpenRouter actual cost this run: unknown \
                 (key usage {} -> {})",
                b.usage.map(fmt).unwrap_or_else(|| "unknown".to_string()),
                a.usage.map(fmt).unwrap_or_else(|| "unknown".to_string()),
            )),
        },
        (Some(b), None) => Some(format!(
            "OpenRouter actual cost this run: unknown \
             (key usage before {}, after unknown)",
            b.usage.map(fmt).unwrap_or_else(|| "unknown".to_string())
        )),
        (None, Some(a)) => Some(format!(
            "OpenRouter actual cost this run: unknown \
             (key usage before unknown, after {})",
            a.usage.map(fmt).unwrap_or_else(|| "unknown".to_string())
        )),
        (None, None) => None,
    }
}

/// Send the end-of-run summaries to Slack: free-request quota and
/// actual cost, both derived from the before/after key snapshots
/// taken around the run.  Either message is skipped independently
/// when its inputs are missing.
pub fn notify_run_summary(before: &Option<KeySnapshot>, after: &Option<KeySnapshot>) {
    notify_quota(
        before.as_ref().and_then(|s| s.remaining),
        after.as_ref().and_then(|s| s.remaining),
    );
    if let Some(msg) = format_cost_message(before.as_ref(), after.as_ref()) {
        notify(&msg);
    }
}

/// Post the hypothetical ("what if free models were not used")
/// OpenRouter cost for this run: diff the before/after
/// `opencode stats --json` per-model token use and price it at
/// live catalog rates paid. Best-effort like the other end-of-run
/// reports — a failure degrades to an `unknown` line (when token
/// use was pulled but pricing could not be) or silence (when
/// stats themselves are unavailable), never aborts the run.
/// See `docs/OPENROUTER_HYPOTHETICAL_COST.MD`.
pub fn notify_hypothetical_cost(stats_before: &Option<String>) {
    let after_text = match opencode_stats_json_output() {
        Ok(s) => s,
        Err(_) => return,
    };
    let Some(after_usage) = hypothetical::parse_stats_json(&after_text) else {
        return;
    };
    let before_usage = match stats_before {
        Some(text) => hypothetical::parse_stats_json(text),
        None => None,
    };
    let Some(before_usage) = before_usage else {
        notify(&hypothetical::format_unknown_line(
            "model use before the run unavailable",
        ));
        return;
    };
    let usages = hypothetical::diff_model_usage(&before_usage, &after_usage);
    if usages.is_empty() {
        notify(&hypothetical::format_unknown_line(
            "no model use recorded for this run",
        ));
        return;
    }
    let reference = hypothetical::reference_model();
    match hypothetical::fetch_pricing_catalog() {
        Ok(catalog) => {
            let report = hypothetical::estimate_cost(&usages, &catalog, &reference);
            notify(&hypothetical::format_slack_line(&report));
        }
        Err(_) => {
            notify(&hypothetical::format_unknown_line(
                "could not fetch OpenRouter pricing catalog",
            ));
        }
    }
}

/// Post the human-readable `opencode stats` dump followed by the
/// hypothetical-cost line (replaces the stats block that used to
/// be duplicated on every terminal exit path).
pub fn notify_stats_and_hypothetical(stats_before: &Option<String>) {
    if let Ok(stats) = opencode_stats_output() {
        notify(&format!("opencode stats:\n{}", stats));
    }
    notify_hypothetical_cost(stats_before);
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
/// Also records an OpenRouter key snapshot before the run and after
/// it finishes, and reports before/after/used free requests plus the
/// run's actual cost (all-time `usage` delta) to Slack on every
/// terminal exit path (best-effort: a failed quota/cost check never
/// aborts the run).  It likewise snapshots `opencode stats --json`
/// before the run and reports the run's hypothetical cost at paid
/// catalog pricing.  See `docs/OPENROUTER_SESSION_COST.MD` and
/// `docs/OPENROUTER_HYPOTHETICAL_COST.MD`.
pub fn run_opencode_safely(cfg: &RunConfig) -> i32 {
    if !git_helpers::is_worktree_clean() {
        eprintln!("Working tree isn't clean; refusing to start.");
        return 1;
    }
    let before = fetch_snapshot();
    let stats_before = opencode_stats_json_output().ok();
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
            notify_run_summary(&before, &fetch_settled_snapshot());
            notify_stats_and_hypothetical(&stats_before);
            return 0;
        }
        notify(&format!("{} failed", cfg.action_name));
        drop(heartbeat);

        let head_changed = git_helpers::current_head()
            .map(|h| h != start_head)
            .unwrap_or(false);
        let dirty = !git_helpers::is_worktree_clean();

        match decide_after_failure(attempt, cfg.max_attempts, sleep_secs, head_changed, dirty) {
            PostFailure::ChangedFiles => {
                notify("OpenCode failed after changing files or commits; stopping for inspection.");
                notify_run_summary(&before, &fetch_settled_snapshot());
                notify_stats_and_hypothetical(&stats_before);
                return status;
            }
            PostFailure::GiveUp => {
                notify(&format!("OpenCode failed after {} attempts.", attempt));
                notify_run_summary(&before, &fetch_settled_snapshot());
                notify_stats_and_hypothetical(&stats_before);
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

    fn snap(remaining: Option<i32>, usage: Option<f64>, byok: Option<f64>) -> KeySnapshot {
        KeySnapshot {
            remaining,
            usage,
            byok_usage: byok,
        }
    }

    #[test]
    fn cost_message_both_present() {
        assert_eq!(
            format_cost_message(
                Some(&snap(Some(42), Some(100.0), Some(1.5))),
                Some(&snap(Some(35), Some(100.125), Some(1.75))),
            ),
            Some(
                "OpenRouter actual cost this run: $0.125000 credit + $0.250000 BYOK \
                 = $0.375000 total (key usage $100.000000 -> $100.125000, \
                 byok usage $1.500000 -> $1.750000)"
                    .to_string()
            )
        );
    }

    #[test]
    fn cost_message_free_model_reports_zero_cost() {
        assert_eq!(
            format_cost_message(
                Some(&snap(Some(42), Some(7.0), Some(0.0))),
                Some(&snap(Some(35), Some(7.0), Some(0.0))),
            ),
            Some(
                "OpenRouter actual cost this run: $0.000000 credit + $0.000000 BYOK \
                 = $0.000000 total (key usage $7.000000 -> $7.000000, \
                 byok usage $0.000000 -> $0.000000)"
                    .to_string()
            )
        );
    }

    #[test]
    fn cost_message_partial_missing_and_no_usage() {
        let before = snap(Some(42), Some(100.0), None);
        assert_eq!(
            format_cost_message(Some(&before), None),
            Some(
                "OpenRouter actual cost this run: unknown \
                 (key usage before $100.000000, after unknown)"
                    .to_string()
            )
        );
        assert_eq!(
            format_cost_message(None, Some(&before)),
            Some(
                "OpenRouter actual cost this run: unknown \
                 (key usage before unknown, after $100.000000)"
                    .to_string()
            )
        );
        assert_eq!(format_cost_message(None, None), None);
        // Snapshots without any usage counter have nothing to report.
        let no_usage = snap(Some(42), None, None);
        assert_eq!(format_cost_message(Some(&no_usage), Some(&no_usage)), None);
        // One side missing usage: unknown, not a guessed $0.
        assert_eq!(
            format_cost_message(Some(&snap(None, None, None)), Some(&before)),
            Some(
                "OpenRouter actual cost this run: unknown \
                 (key usage unknown -> $100.000000)"
                    .to_string()
            )
        );
    }

    #[test]
    fn settle_config_defaults_and_clamps() {
        assert_eq!(parse_settle_config(None, None), (3, 5));
        assert_eq!(parse_settle_config(Some("1"), Some("0")), (1, 0));
        assert_eq!(parse_settle_config(Some(" 4 "), Some("2")), (4, 2));
        assert_eq!(parse_settle_config(Some("99"), Some("999")), (6, 60));
        assert_eq!(parse_settle_config(Some("0"), Some("-1")), (1, 5));
        assert_eq!(parse_settle_config(Some("abc"), Some("")), (3, 5));
    }

    #[test]
    fn cost_settled_when_counters_stop_moving() {
        let a = snap(None, Some(100.0), Some(1.0));
        let same = snap(None, Some(100.0), Some(1.0));
        let moved = snap(None, Some(100.001), Some(1.0));
        let byok_moved = snap(None, Some(100.0), Some(1.001));
        assert!(cost_settled(&a, &same));
        assert!(!cost_settled(&a, &moved));
        assert!(!cost_settled(&a, &byok_moved));
        // No usage counters at all: nothing left to settle.
        let empty = snap(Some(1), None, None);
        assert!(cost_settled(&empty, &a));
    }

    #[test]
    fn sanitize_app_tag_slugifies() {
        assert_eq!(sanitize_app_tag("Implement Now!"), "implement-now");
        assert_eq!(sanitize_app_tag("--Already--Slugged--"), "already--slugged");
        assert_eq!(
            sanitize_app_tag("godot-tetris-opencode-implement"),
            "godot-tetris-opencode-implement"
        );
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
