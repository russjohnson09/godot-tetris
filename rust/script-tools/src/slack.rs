//! Minimal Slack Web API client built on `curl`.
//!
//! We shell out to `curl` (the same tools the bash scripts use) and
//! parse the small, predictable JSON responses with string helpers.
//! The pure helpers (`build_*_payload`, `extract_*`) are unit tested.

use std::io::Read;
use std::path::Path;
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
        return Err(format!("curl failed with status {}: {}", output.status, stderr.trim()));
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
        let mut chars = stripped.chars();
        let mut prev_backslash = false;
        while let Some(c) = chars.next() {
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
        let err = extract_error(body).unwrap_or_else(|| "unknown error".to_string());
        Err(err)
    }
}

/// Post a message to Slack. Returns the raw response body on success.
pub fn post_message(token: &str, channel: &str, text: &str, thread_ts: Option<&str>) -> Result<String, String> {
    let payload = build_post_message_payload(channel, text, thread_ts);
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
    parse_slack_response(&body).map(|_| body)
}

/// Upload a single file using Slack's external upload flow.
///
/// Returns the `file_id` on success.
pub fn get_upload_url(token: &str, filename: &str, length: u64) -> Result<(String, String), String> {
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
    let upload_url = extract_string_field(&body, "upload_url").ok_or_else(|| "missing upload_url".to_string())?;
    let file_id = extract_string_field(&body, "file_id").ok_or_else(|| "missing file_id".to_string())?;
    Ok((upload_url, file_id))
}

/// POST the file bytes to the pre-signed `upload_url`.
pub fn upload_file_bytes(upload_url: &str, path: &Path) -> Result<(), String> {
    let file_arg = format!("file=@{}", path.display());
    let args = ["-fsS".to_string(), "-X".to_string(), "POST".to_string(), "-F".to_string(), file_arg, upload_url.to_string()];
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
        .map(|(id, title)| format!("{{\"id\":\"{}\",\"title\":\"{}\"}}", json_escape(id), json_escape(title)))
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
        if !ts.is_empty() {
            if s.ends_with('}') {
                s.pop();
                s.push_str(&format!(",\"thread_ts\":\"{}\"}}", json_escape(ts)));
            }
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
    let mut f = std::fs::File::open(path).map_err(|e| format!("cannot open {}: {}", path.display(), e))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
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
        assert_eq!(extract_ts("{\"ok\":true,\"ts\":\"123.456\"}"), Some("123.456".to_string()));
        assert_eq!(extract_ts("{\"ok\":true}"), None);
    }

    #[test]
    fn parse_slack_response_ok_and_error() {
        assert!(parse_slack_response("{\"ok\":true}").is_ok());
        let err = parse_slack_response("{\"ok\":false,\"error\":\"channel_not_found\"}").unwrap_err();
        assert_eq!(err, "channel_not_found");
    }

    #[test]
    fn complete_upload_payload_shapes() {
        let files = vec![("F1".to_string(), "a.png".to_string())];
        let p = build_complete_upload_payload("C1", None, None, &files);
        assert_eq!(p, "{\"files\":[{\"id\":\"F1\",\"title\":\"a.png\"}],\"channel_id\":\"C1\"}");
        let p2 = build_complete_upload_payload("C1", Some("note"), Some("111.2"), &files);
        assert!(p2.contains("\"initial_comment\":\"note\""));
        assert!(p2.contains("\"thread_ts\":\"111.2\""));
    }
}
