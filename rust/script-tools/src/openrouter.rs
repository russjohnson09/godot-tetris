//! OpenRouter quota and actual-cost checking.
//!
//! The bash version queries `GET https://openrouter.ai/api/v1/key`
//! with `jq -c '.data.free_model_daily_requests.remaining'`.  We do
//! the same endpoint via curl and parse the numbers out of the JSON
//! with small string helpers.
//!
//! The same response also carries the API key's actual billed usage
//! in USD: `data.usage` (all-time OpenRouter credit spend) and
//! `data.byok_usage` (all-time estimated BYOK inference spend).
//! Snapshotting those counters before and after an OpenCode run and
//! subtracting gives the actual cost of that run, with the regular
//! inference key — no management key and no per-generation ids are
//! needed.  See `docs/OPENROUTER_SESSION_COST.MD`.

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

/// Parse a numeric JSON field (`"field": <number>`) out of a response
/// body.  Returns `None` when the field is missing, `null`, or not a
/// number.  Tolerates whitespace around the colon and JSON numbers
/// written as integers, decimals, or exponents.
///
/// Searching for the quoted `"field"` (including both quotes) is what
/// keeps `usage` distinct from `usage_daily` and `byok_usage`: the
/// needle `"usage"` does not occur inside `"usage_daily"` (the next
/// character is `_`, not `"`) nor inside `"byok_usage"` (the character
/// before `usage` is `_`, not `"`).
pub fn parse_numeric_field(json: &str, field: &str) -> Option<f64> {
    let needle = format!("\"{}\"", field);
    let pos = json.find(&needle)?;
    let after = json[pos + needle.len()..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    let mut token = String::new();
    for ch in after.chars() {
        if ch.is_ascii_digit() || matches!(ch, '-' | '+' | '.' | 'e' | 'E') {
            token.push(ch);
        } else {
            break;
        }
    }
    if token.is_empty() || token == "-" || token == "+" {
        return None;
    }
    token.parse::<f64>().ok()
}

/// One snapshot of the counters `GET /api/v1/key` reports for a key.
///
/// * `remaining` — `free_model_daily_requests.remaining` (requests
///   left today; resets at UTC midnight).
/// * `usage` — `data.usage`, all-time OpenRouter credit spend in USD.
///   Never resets, so `after.usage - before.usage` is a run's actual
///   billed OpenRouter cost even when the run crosses UTC midnight
///   (unlike `usage_daily`, which would reset under it).
/// * `byok_usage` — `data.byok_usage`, all-time estimated inference
///   spend on the account's own provider (BYOK) keys in USD.  Reported
///   separately because it is an estimate of external spend, not an
///   OpenRouter credit charge.
#[derive(Debug, Clone, PartialEq)]
pub struct KeySnapshot {
    pub remaining: Option<i32>,
    pub usage: Option<f64>,
    pub byok_usage: Option<f64>,
}

impl KeySnapshot {
    /// True when the response carried none of the fields we read
    /// (e.g. an error body), so callers can treat it as "no data".
    pub fn is_empty(&self) -> bool {
        self.remaining.is_none() && self.usage.is_none() && self.byok_usage.is_none()
    }
}

/// Parse a `GET /api/v1/key` response body into a [`KeySnapshot`].
pub fn parse_key_snapshot(json: &str) -> KeySnapshot {
    KeySnapshot {
        remaining: parse_remaining(json),
        usage: parse_numeric_field(json, "usage"),
        byok_usage: parse_numeric_field(json, "byok_usage"),
    }
}

/// Fetch the current key snapshot from OpenRouter.
pub fn fetch_key_snapshot(api_key: &str) -> Result<KeySnapshot, String> {
    let auth = format!("Authorization: Bearer {}", api_key);
    let args = [
        "-fsS".to_string(),
        "-H".to_string(),
        auth,
        "https://openrouter.ai/api/v1/key".to_string(),
    ];
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let body = run_curl(&arg_refs)?;
    let snapshot = parse_key_snapshot(&body);
    if snapshot.is_empty() {
        return Err("missing usage/remaining in response".to_string());
    }
    Ok(snapshot)
}

/// Fetch the current remaining-quota value from OpenRouter.
pub fn check_quota(api_key: &str) -> Result<i32, String> {
    fetch_key_snapshot(api_key)?
        .remaining
        .ok_or_else(|| "missing remaining in response".to_string())
}

/// The actual cost of one run, derived from before/after snapshots.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionCost {
    /// OpenRouter credits billed during the run, in USD.
    pub credit_usd: f64,
    /// Estimated BYOK inference spend during the run, in USD
    /// (0.0 when a snapshot did not report `byok_usage`).
    pub byok_usd: f64,
    /// `credit_usd + byok_usd`.
    pub total_usd: f64,
}

/// Actual cost between two snapshots: the delta of the all-time
/// `usage` counter (plus the `byok_usage` delta, when reported).
///
/// Returns `None` when either snapshot lacks `usage`, because then
/// no actual credit cost can be claimed.  A negative delta is
/// returned as-is rather than clamped, so an anomaly (e.g. the key
/// being rotated mid-run) stays visible instead of reading as $0.
pub fn session_cost(before: &KeySnapshot, after: &KeySnapshot) -> Option<SessionCost> {
    let credit_usd = after.usage? - before.usage?;
    let byok_usd = match (before.byok_usage, after.byok_usage) {
        (Some(b), Some(a)) => a - b,
        _ => 0.0,
    };
    Some(SessionCost {
        credit_usd,
        byok_usd,
        total_usd: credit_usd + byok_usd,
    })
}

/// Decide whether quota is available and which model to use.
///
/// Pure helper used by the binary so the policy is unit testable:
/// returns `(is_available, message)` where message mirrors the bash
/// slack notifications.
pub fn quota_status(remaining: i32) -> (bool, Option<String>) {
    if remaining > 0 {
        (
            true,
            Some(format!("Open router has {} requests left today", remaining)),
        )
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
    fn parse_numeric_field_int_float_and_exponent() {
        assert_eq!(parse_numeric_field("{\"usage\":42}", "usage"), Some(42.0));
        assert_eq!(
            parse_numeric_field("{\"usage\": 420.006262049}", "usage"),
            Some(420.006262049)
        );
        assert_eq!(
            parse_numeric_field("{\"usage\":1.5e-3}", "usage"),
            Some(0.0015)
        );
        assert_eq!(parse_numeric_field("{\"usage\":0}", "usage"), Some(0.0));
    }

    #[test]
    fn parse_numeric_field_missing_null_and_non_numeric() {
        assert_eq!(parse_numeric_field("{}", "usage"), None);
        assert_eq!(parse_numeric_field("{\"usage\":null}", "usage"), None);
        assert_eq!(parse_numeric_field("not json", "usage"), None);
        assert_eq!(parse_numeric_field("{\"usage\":\"12\"}", "usage"), None);
    }

    #[test]
    fn parse_numeric_field_does_not_confuse_similar_names() {
        // `usage_daily` / `byok_usage` appear before `usage`: the
        // quoted needle must still land on the exact field.
        let body = "{\"usage_daily\":9.9,\"byok_usage\":2.5,\"usage\":420.25,\"usage_weekly\":9.9}";
        assert_eq!(parse_numeric_field(body, "usage"), Some(420.25));
        assert_eq!(parse_numeric_field(body, "byok_usage"), Some(2.5));
        assert_eq!(parse_numeric_field(body, "usage_daily"), Some(9.9));
    }

    #[test]
    fn parse_key_snapshot_from_key_response() {
        // Shape of GET /api/v1/key (see docs/OPENROUTER_SESSION_COST.MD).
        let body = "{\"data\":{\"label\":\"sk-or-...6ed\",\"limit\":500,\
            \"limit_remaining\":406.54,\"usage\":420.006262049,\
            \"usage_daily\":93.456565498,\"usage_weekly\":93.456565498,\
            \"usage_monthly\":420.006262049,\"byok_usage\":0,\
            \"byok_usage_daily\":0,\
            \"free_model_daily_requests\":{\"used\":8,\"limit\":50,\"remaining\":42}}}";
        let snap = parse_key_snapshot(body);
        assert_eq!(snap.remaining, Some(42));
        assert_eq!(snap.usage, Some(420.006262049));
        assert_eq!(snap.byok_usage, Some(0.0));
        assert!(!snap.is_empty());
    }

    #[test]
    fn parse_key_snapshot_empty_body() {
        let snap = parse_key_snapshot("{\"error\":{\"code\":401}}");
        assert!(snap.is_empty());
    }

    #[test]
    fn session_cost_is_usage_delta() {
        let before = KeySnapshot {
            remaining: Some(42),
            usage: Some(100.0),
            byok_usage: Some(1.5),
        };
        let after = KeySnapshot {
            remaining: Some(35),
            usage: Some(100.125),
            byok_usage: Some(1.75),
        };
        let cost = session_cost(&before, &after).unwrap();
        assert_eq!(cost.credit_usd, 0.125);
        assert_eq!(cost.byok_usd, 0.25);
        assert_eq!(cost.total_usd, 0.375);
    }

    #[test]
    fn session_cost_free_model_is_zero() {
        let before = KeySnapshot {
            remaining: Some(42),
            usage: Some(7.0),
            byok_usage: Some(0.0),
        };
        let after = KeySnapshot {
            remaining: Some(35),
            usage: Some(7.0),
            byok_usage: Some(0.0),
        };
        let cost = session_cost(&before, &after).unwrap();
        assert_eq!(cost.total_usd, 0.0);
    }

    #[test]
    fn session_cost_missing_usage_is_none() {
        let with = KeySnapshot {
            remaining: None,
            usage: Some(7.0),
            byok_usage: None,
        };
        let without = KeySnapshot {
            remaining: None,
            usage: None,
            byok_usage: None,
        };
        assert_eq!(session_cost(&without, &with), None);
        assert_eq!(session_cost(&with, &without), None);
        // BYOK missing from both snapshots still yields the credit cost.
        let cost = session_cost(
            &with,
            &KeySnapshot {
                usage: Some(8.0),
                ..with.clone()
            },
        )
        .unwrap();
        assert_eq!(cost.credit_usd, 1.0);
        assert_eq!(cost.byok_usd, 0.0);
    }

    #[test]
    fn session_cost_negative_delta_is_not_clamped() {
        // All-time usage should never go down; if it does (rotated
        // key, ...), surface it instead of silently reporting $0.
        let before = KeySnapshot {
            remaining: None,
            usage: Some(10.0),
            byok_usage: None,
        };
        let after = KeySnapshot {
            remaining: None,
            usage: Some(9.0),
            byok_usage: None,
        };
        assert_eq!(session_cost(&before, &after).unwrap().credit_usd, -1.0);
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
