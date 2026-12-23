//! Minimal Slack Web API client built on `curl`.
//!
//! We shell out to `curl` (the same tools the bash scripts use) and
//! parse the small, predictable JSON responses with string helpers.
//! The pure helpers (`build_*_payload`, `extract_*`) are unit tested.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Run `curl` and return stdout as a string.
pub fn run_curl(args: &[&str]) -> Result<String, String> {
    let output = Command::new("curl")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("failed to run curl: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(format!(
            "curl failed with status {}: {}",
            output.status,
            stderr.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Escape a string for inclusion inside a JSON string literal.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Build the JSON body for `chat.postMessage`.
pub fn build_post_message_payload(channel: &str, text: &str, thread_ts: Option<&str>) -> String {
    let mut s = format!(
        "{{\"channel\":\"{}\",\"text\":\"{}\"}}",
        json_escape(channel),
        json_escape(text)
    );
    if let Some(ts) = thread_ts {
        if !ts.is_empty() {
            s = format!(
                "{{\"channel\":\"{}\",\"text\":\"{}\",\"thread_ts\":\"{}\"}}",
                json_escape(channel),
                json_escape(text),
                json_escape(ts)
            );
        }
    }
    s
}

/// Return true if the Slack JSON response has `"ok":true`.
pub fn extract_ok(body: &str) -> bool {
    let trimmed: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    trimmed.contains("\"ok\":true")
}

/// Extract the `"error"` field from a Slack JSON response, if present.
pub fn extract_error(body: &str) -> Option<String> {
    extract_string_field(body, "error")
}

/// Extract the `"ts"` field from a Slack JSON response, if present.
pub fn extract_ts(body: &str) -> Option<String> {
    extract_string_field(body, "ts")
}

/// Extract a quoted string value for `key` from a flat JSON object.
///
/// This is a tiny helper tuned for Slack/OpenRouter responses, where
/// the fields we need are top-level strings.  It is not a general
/// JSON parser.
pub fn extract_string_field(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":", key);
    let start = body.find(&needle)? + needle.len();
    let rest = body[start..].trim_start();
    if let Some(stripped) = rest.strip_prefix('"') {
        let mut out = String::new();
        let chars = stripped.chars();
        let mut prev_backslash = false;
        for c in chars {
            if c == '"' && !prev_backslash {
                return Some(out);
            }
            if c == '\\' && !prev_backslash {
                prev_backslash = true;
                continue;
            }
            if prev_backslash {
                match c {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    other => out.push(other),
                }
                prev_backslash = false;
                continue;
            }
            out.push(c);
        }
    }
    None
}

/// Extract a string field after running `jq -r` would be overkill;
/// this is the unit-testable pure helper.
pub fn parse_slack_response(body: &str) -> Result<String, String> {
    if extract_ok(body) {
        Ok(body.to_string())
    } else {
        Err(format_slack_error(body))
    }
}

/// Format the error in a Slack response body as a single message.
///
/// Plain errors are returned as just the error code (existing
/// behaviour). `missing_scope` is expanded with Slack's `needed` /
/// `provided` fields and an actionable hint, because the bare code
/// gives no clue what to fix: e.g. file uploads fail with
/// `{"ok":false,"error":"missing_scope","needed":"files:write","provided":"chat:write"}`
/// when `SLACK_BOT_TOKEN` was issued to a Slack app that only has
/// the `chat:write` scope (see `files.getUploadURLExternal` /
/// `files.completeUploadExternal` in the Slack API docs — both
/// require the `files:write` bot scope).
pub fn format_slack_error(body: &str) -> String {
    let err = extract_error(body).unwrap_or_else(|| "unknown error".to_string());
    if err != "missing_scope" {
        return err;
    }
    let needed = extract_string_field(body, "needed").unwrap_or_default();
    let provided = extract_string_field(body, "provided").unwrap_or_default();
    if needed.is_empty() {
        return "missing_scope: SLACK_BOT_TOKEN does not have the OAuth scope this \
                Slack API call requires; add the required scope to the Slack \
                app, reinstall it, and update SLACK_BOT_TOKEN"
            .to_string();
    }
    if provided.is_empty() {
        format!(
            "missing_scope: SLACK_BOT_TOKEN needs the '{}' scope; add '{}' to \
             the Slack app's bot token scopes, reinstall the app to the \
             workspace, and update SLACK_BOT_TOKEN",
            needed, needed
        )
    } else {
        format!(
            "missing_scope: SLACK_BOT_TOKEN needs the '{}' scope but only has \
             '{}'; add '{}' to the Slack app's bot token scopes, reinstall \
             the app to the workspace, and update SLACK_BOT_TOKEN",
            needed, provided, needed
        )
    }
}

/// Pure layout for the per-channel session thread file:
/// `<state_dir>/opencode-slack-<run_id>-<channel>.thread`.
pub fn thread_file_path_from(state_dir: &str, run_id: &str, channel: &str) -> PathBuf {
    PathBuf::from(state_dir).join(format!("opencode-slack-{}-{}.thread", run_id, channel))
}

/// Resolve the session thread file for `channel` from the environment:
/// `SLACK_THREAD_FILE` wins, otherwise
/// `${RUNNER_TEMP:-${TMPDIR:-/tmp}}/opencode-slack-<run>-<channel>.thread`
/// (same layout the bash scripts used).
pub fn thread_file_path(channel: &str) -> PathBuf {
    if let Ok(p) = std::env::var("SLACK_THREAD_FILE") {
        return PathBuf::from(p);
    }
    let state_dir = std::env::var("RUNNER_TEMP")
        .or_else(|_| std::env::var("TMPDIR"))
        .unwrap_or_else(|_| "/tmp".to_string());
    let run_id = std::env::var("GITHUB_RUN_ID").unwrap_or_else(|_| "local".to_string());
    thread_file_path_from(&state_dir, &run_id, channel)
}

/// Read the session thread timestamp stored at `path`, if any.
pub fn read_thread_ts_at(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok().filter(|s| !s.is_empty())
}

/// Persist the session thread timestamp at `path` (best-effort, via a
/// temp file + rename so a crash cannot leave a half-written value).
pub fn save_thread_ts_at(path: &Path, ts: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("tmp");
    let _ = std::fs::write(&tmp, ts);
    let _ = std::fs::rename(&tmp, path);
}

/// Read the session thread timestamp for `channel`, if one was saved.
pub fn read_thread_ts(channel: &str) -> Option<String> {
    read_thread_ts_at(&thread_file_path(channel))
}

/// Save the session thread timestamp for `channel`.
pub fn save_thread_ts(channel: &str, ts: &str) {
    save_thread_ts_at(&thread_file_path(channel), ts);
}

/// The thread anchor of a `chat.postMessage` response: the message's
/// `thread_ts` if present (equal to `ts` for a new top-level message,
/// or the parent's ts for a reply), otherwise the top-level `ts`.
pub fn thread_anchor(body: &str) -> Option<String> {
    extract_string_field(body, "thread_ts")
        .filter(|s| !s.is_empty())
        .or_else(|| extract_ts(body).filter(|s| !s.is_empty()))
}

/// Decide which thread a post belongs to: an explicit (non-empty)
/// caller-supplied `thread_ts` wins, otherwise the session value.
pub fn resolve_thread_ts(explicit: Option<&str>, session: Option<&str>) -> Option<String> {
    explicit
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .or_else(|| session.filter(|t| !t.is_empty()).map(|t| t.to_string()))
}

/// Post a message to Slack. Returns the raw response body on success.
///
/// Session threading: when `thread_ts` is `None`, the thread saved for
/// this channel in the session file is used, so follow-up calls land in
/// the same thread. After the first successful call, the response's
/// thread anchor is saved into the session; calls that pass an explicit
/// `thread_ts` never overwrite the session.
pub fn post_message(
    token: &str,
    channel: &str,
    text: &str,
    thread_ts: Option<&str>,
) -> Result<String, String> {
    let explicit = thread_ts.filter(|t| !t.is_empty());
    let effective = resolve_thread_ts(explicit, read_thread_ts(channel).as_deref());
    let payload = build_post_message_payload(channel, text, effective.as_deref());
    let auth = format!("Authorization: Bearer {}", token);
    let args = [
        "-fsS".to_string(),
        "-H".to_string(),
        auth,
        "-H".to_string(),
        "Content-Type: application/json; charset=utf-8".to_string(),
        "--data".to_string(),
        payload,
        "https://slack.com/api/chat.postMessage".to_string(),
    ];
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let body = run_curl(&arg_refs)?;
    parse_slack_response(&body)?;
    if explicit.is_none() {
        if let Some(anchor) = thread_anchor(&body) {
            save_thread_ts(channel, &anchor);
        }
    }
    Ok(body)
}

/// Upload a single file using Slack's external upload flow.
///
/// Returns the `file_id` on success.
pub fn get_upload_url(
    token: &str,
    filename: &str,
    length: u64,
) -> Result<(String, String), String> {
    let auth = format!("Authorization: Bearer {}", token);
    let args = [
        "-fsS".to_string(),
        "-H".to_string(),
        auth,
        "-F".to_string(),
        format!("filename={}", filename),
        "-F".to_string(),
        format!("length={}", length),
        "https://slack.com/api/files.getUploadURLExternal".to_string(),
    ];
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let body = run_curl(&arg_refs)?;
    parse_slack_response(&body)?;
    let upload_url = extract_string_field(&body, "upload_url")
        .ok_or_else(|| "missing upload_url".to_string())?;
    let file_id =
        extract_string_field(&body, "file_id").ok_or_else(|| "missing file_id".to_string())?;
    Ok((upload_url, file_id))
}

/// POST the file bytes to the pre-signed `upload_url`.
///
/// Slack's `files.getUploadURLExternal` docs say the file can be
/// sent as raw bytes or multipart form-encoded; raw bytes
/// (`--data-binary @FILE`) need no multipart field name, unlike the
/// old `-F file=@FILE` form which named a field Slack does not
/// document for this endpoint (its example uses `filename=`).
pub fn upload_file_bytes(upload_url: &str, path: &Path) -> Result<(), String> {
    let file_arg = format!("@{}", path.display());
    let args = [
        "-fsS".to_string(),
        "-X".to_string(),
        "POST".to_string(),
        "--data-binary".to_string(),
        file_arg,
        upload_url.to_string(),
    ];
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    run_curl(&arg_refs)?;
    Ok(())
}

/// Build the JSON body for `files.completeUploadExternal`.
pub fn build_complete_upload_payload(
    channel: &str,
    comment: Option<&str>,
    thread_ts: Option<&str>,
    files: &[(String, String)],
) -> String {
    let files_json: Vec<String> = files
        .iter()
        .map(|(id, title)| {
            format!(
                "{{\"id\":\"{}\",\"title\":\"{}\"}}",
                json_escape(id),
                json_escape(title)
            )
        })
        .collect();
    let mut s = format!(
        "{{\"files\":[{}],\"channel_id\":\"{}\"}}",
        files_json.join(","),
        json_escape(channel)
    );
    if let Some(c) = comment {
        if !c.is_empty() {
            // insert initial_comment before closing brace
            s = format!(
                "{{\"files\":[{}],\"channel_id\":\"{}\",\"initial_comment\":\"{}\"}}",
                files_json.join(","),
                json_escape(channel),
                json_escape(c)
            );
        }
    }
    if let Some(ts) = thread_ts {
        if !ts.is_empty() && s.ends_with('}') {
            s.pop();
            s.push_str(&format!(",\"thread_ts\":\"{}\"}}", json_escape(ts)));
        }
    }
    s
}

/// Complete an external upload. Returns the raw response body.
pub fn complete_upload(
    token: &str,
    channel: &str,
    comment: Option<&str>,
    thread_ts: Option<&str>,
    files: &[(String, String)],
) -> Result<String, String> {
    let payload = build_complete_upload_payload(channel, comment, thread_ts, files);
    let auth = format!("Authorization: Bearer {}", token);
    let args = [
        "-fsS".to_string(),
        "-H".to_string(),
        auth,
        "-H".to_string(),
        "Content-Type: application/json; charset=utf-8".to_string(),
        "--data".to_string(),
        payload,
        "https://slack.com/api/files.completeUploadExternal".to_string(),
    ];
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let body = run_curl(&arg_refs)?;
    parse_slack_response(&body).map(|_| body)
}

/// Read an entire file into memory (used for length before upload).
pub fn file_length(path: &Path) -> Result<u64, String> {
    let mut f =
        std::fs::File::open(path).map_err(|e| format!("cannot open {}: {}", path.display(), e))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)
        .map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    Ok(buf.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_without_thread_ts() {
        let p = build_post_message_payload("C123", "hello", None);
        assert_eq!(p, "{\"channel\":\"C123\",\"text\":\"hello\"}");
    }

    #[test]
    fn payload_with_thread_ts() {
        let p = build_post_message_payload("C123", "hi", Some("123.456"));
        assert_eq!(
            p,
            "{\"channel\":\"C123\",\"text\":\"hi\",\"thread_ts\":\"123.456\"}"
        );
    }

    #[test]
    fn payload_escapes_quotes_and_newlines() {
        let p = build_post_message_payload("C", "a \"quoted\" \n line", None);
        assert!(p.contains("\\\"quoted\\\""));
        assert!(p.contains("\\n"));
    }

    #[test]
    fn extract_ok_true_and_false() {
        assert!(extract_ok("{\"ok\":true,\"ts\":\"1.2\"}"));
        assert!(extract_ok("{\"ok\": true}"));
        assert!(!extract_ok("{\"ok\":false,\"error\":\"bad\"}"));
    }

    #[test]
    fn extract_error_field() {
        assert_eq!(
            extract_error("{\"ok\":false,\"error\":\"invalid_auth\"}"),
            Some("invalid_auth".to_string())
        );
        assert_eq!(extract_error("{\"ok\":true}"), None);
    }

    #[test]
    fn extract_ts_field() {
        assert_eq!(
            extract_ts("{\"ok\":true,\"ts\":\"123.456\"}"),
            Some("123.456".to_string())
        );
        assert_eq!(extract_ts("{\"ok\":true}"), None);
    }

    #[test]
    fn parse_slack_response_ok_and_error() {
        assert!(parse_slack_response("{\"ok\":true}").is_ok());
        let err =
            parse_slack_response("{\"ok\":false,\"error\":\"channel_not_found\"}").unwrap_err();
        assert_eq!(err, "channel_not_found");
    }

    #[test]
    fn missing_scope_error_is_actionable() {
        // Real response from files.getUploadURLExternal when the
        // token only has the chat:write scope (see
        // format_slack_error): the bare code was unactionable.
        let body = "{\"ok\":false,\"error\":\"missing_scope\",\"needed\":\"files:write\",\"provided\":\"chat:write\"}";
        let err = parse_slack_response(body).unwrap_err();
        assert!(err.contains("missing_scope"), "{}", err);
        assert!(err.contains("files:write"), "{}", err);
        assert!(err.contains("chat:write"), "{}", err);
        assert!(err.contains("SLACK_BOT_TOKEN"), "{}", err);
        assert!(err.contains("reinstall"), "{}", err);
        // Non-scope errors still surface as the bare error code.
        assert_eq!(
            format_slack_error("{\"ok\":false,\"error\":\"invalid_auth\"}"),
            "invalid_auth"
        );
    }

    #[test]
    fn extract_upload_url_with_escaped_slashes() {
        // Slack returns upload_url with `\/` escapes; the extracted
        // URL must be usable as-is by curl.
        let body = "{\"ok\":true,\"upload_url\":\"https:\\/\\/files.slack.com\\/upload\\/v1\\/ABC123\",\"file_id\":\"F123\"}";
        assert_eq!(
            extract_string_field(body, "upload_url"),
            Some("https://files.slack.com/upload/v1/ABC123".to_string())
        );
        assert_eq!(
            extract_string_field(body, "file_id"),
            Some("F123".to_string())
        );
    }

    #[test]
    fn thread_anchor_prefers_thread_ts() {
        // Reply: thread_ts is the parent, ts is this message.
        let body = "{\"ok\":true,\"channel\":\"C1\",\"ts\":\"222.2\",\"message\":{\"ts\":\"222.2\",\"thread_ts\":\"111.1\"}}";
        assert_eq!(thread_anchor(body), Some("111.1".to_string()));
    }

    #[test]
    fn thread_anchor_top_level_message() {
        // New top-level message: thread_ts equals ts.
        let body = "{\"ok\":true,\"channel\":\"C1\",\"ts\":\"111.1\",\"message\":{\"ts\":\"111.1\",\"thread_ts\":\"111.1\"}}";
        assert_eq!(thread_anchor(body), Some("111.1".to_string()));
    }

    #[test]
    fn thread_anchor_falls_back_to_ts() {
        assert_eq!(
            thread_anchor("{\"ok\":true,\"ts\":\"123.456\"}"),
            Some("123.456".to_string())
        );
        assert_eq!(thread_anchor("{\"ok\":true}"), None);
        assert_eq!(thread_anchor("{\"ok\":true,\"thread_ts\":\"\"}"), None);
    }

    #[test]
    fn resolve_thread_ts_precedence() {
        assert_eq!(
            resolve_thread_ts(Some("9.9"), Some("1.1")),
            Some("9.9".to_string())
        );
        assert_eq!(
            resolve_thread_ts(None, Some("1.1")),
            Some("1.1".to_string())
        );
        assert_eq!(
            resolve_thread_ts(Some(""), Some("1.1")),
            Some("1.1".to_string())
        );
        assert_eq!(resolve_thread_ts(None, Some("")), None);
        assert_eq!(resolve_thread_ts(None, None), None);
    }

    #[test]
    fn thread_file_path_layout() {
        let p = thread_file_path_from("/tmp/state", "4242", "C123");
        assert_eq!(
            p,
            PathBuf::from("/tmp/state/opencode-slack-4242-C123.thread")
        );
        let p = thread_file_path_from("/tmp/state", "local", "C123");
        assert_eq!(
            p,
            PathBuf::from("/tmp/state/opencode-slack-local-C123.thread")
        );
    }

    #[test]
    fn session_thread_ts_round_trip() {
        let dir =
            std::env::temp_dir().join(format!("script-tools-slack-test-{}", std::process::id()));
        let path = dir.join("session.thread");
        assert_eq!(read_thread_ts_at(&path), None);
        save_thread_ts_at(&path, "1700000000.000100");
        assert_eq!(
            read_thread_ts_at(&path),
            Some("1700000000.000100".to_string())
        );
        save_thread_ts_at(&path, "1700000001.000200");
        assert_eq!(
            read_thread_ts_at(&path),
            Some("1700000001.000200".to_string())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn complete_upload_payload_shapes() {
        let files = vec![("F1".to_string(), "a.png".to_string())];
        let p = build_complete_upload_payload("C1", None, None, &files);
        assert_eq!(
            p,
            "{\"files\":[{\"id\":\"F1\",\"title\":\"a.png\"}],\"channel_id\":\"C1\"}"
        );
        let p2 = build_complete_upload_payload("C1", Some("note"), Some("111.2"), &files);
        assert!(p2.contains("\"initial_comment\":\"note\""));
        assert!(p2.contains("\"thread_ts\":\"111.2\""));
    }
}
