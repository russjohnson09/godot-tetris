//! OpenRouter quota checking.
//!
//! The bash version queries `GET https://openrouter.ai/api/v1/key`
//! with `jq -c '.data.free_model_daily_requests.remaining'`.  We do
//! the same endpoint via curl and parse the number out of the JSON
//! with a small string helper.

use crate::slack::run_curl;

/// Parse `data.free_model_daily_requests.remaining` from a response body.
///
/// Returns `None` if the field is missing or not a number.
/// Tolerates whitespace around the colon (`"remaining" : 7`).
pub fn parse_remaining(json: &str) -> Option<i32> {
    let needle = "\"remaining\"";
    let pos = json.find(needle)?;
    let after = json[pos + needle.len()..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    let mut digits = String::new();
    for ch in after.chars() {
        if ch.is_ascii_digit() || ch == '-' {
            digits.push(ch);
        } else {
            break;
        }
    }
    if digits.is_empty() || digits == "-" {
        return None;
    }
    digits.parse::<i32>().ok()
}

/// Fetch the current remaining-quota value from OpenRouter.
pub fn check_quota(api_key: &str) -> Result<i32, String> {
    let auth = format!("Authorization: Bearer {}", api_key);
    let args = ["-fsS".to_string(), "-H".to_string(), auth, "https://openrouter.ai/api/v1/key".to_string()];
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let body = run_curl(&arg_refs)?;
    parse_remaining(&body).ok_or_else(|| "missing remaining in response".to_string())
}

/// Decide whether quota is available and which model to use.
///
/// Pure helper used by the binary so the policy is unit testable:
/// returns `(is_available, message)` where message mirrors the bash
/// slack notifications.
pub fn quota_status(remaining: i32) -> (bool, Option<String>) {
    if remaining > 0 {
        (true, Some(format!("Open router has {} requests left today", remaining)))
    } else {
        (false, Some("Openrouter free model exhausted".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_remaining_from_response() {
        let body = "{\"data\":{\"free_model_daily_requests\":{\"remaining\":42,\"limit\":50}}}";
        assert_eq!(parse_remaining(body), Some(42));
    }

    #[test]
    fn parse_remaining_zero() {
        let body = "{\"data\":{\"free_model_daily_requests\":{\"remaining\":0}}}";
        assert_eq!(parse_remaining(body), Some(0));
    }

    #[test]
    fn parse_remaining_missing() {
        assert_eq!(parse_remaining("{}"), None);
        assert_eq!(parse_remaining("not json"), None);
    }

    #[test]
    fn parse_remaining_with_whitespace() {
        let body = "{\"remaining\" : 7, \"other\": 1}";
        assert_eq!(parse_remaining(body), Some(7));
    }

    #[test]
    fn quota_status_available_and_exhausted() {
        let (avail, msg) = quota_status(5);
        assert!(avail);
        assert_eq!(msg.unwrap(), "Open router has 5 requests left today");

        let (avail, msg) = quota_status(0);
        assert!(!avail);
        assert_eq!(msg.unwrap(), "Openrouter free model exhausted");

        let (avail, _) = quota_status(-1);
        assert!(!avail);
    }
}
