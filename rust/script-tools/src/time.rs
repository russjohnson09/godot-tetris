//! UTC time helpers.
//!
//! `print_hours_til_midnight` in the bash scripts prints how many full
//! hours (and minutes) remain until the next UTC midnight.  We compute
//! the same value from a `SystemTime` so tests can pass a fixed time.

use std::time::{Duration, SystemTime};

/// Seconds from `now` until the following UTC midnight.
///
/// Floor-divides like the bash version does (`$((remaining / 3600))`),
/// so a remaining time of 90 minutes reports 1 hour.
pub fn hours_til_midnight_utc(now: SystemTime) -> (i64, i64) {
    let epoch = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let secs_until_midnight = 86_400 - (epoch % 86_400);
    let hours = (secs_until_midnight / 3_600) as i64;
    let minutes = (secs_until_midnight / 60) as i64;
    (hours, minutes)
}

/// Seconds from `now` until next UTC midnight (for tests / callers that
/// want the raw value when they construct their own `SystemTime`).
pub fn seconds_until_midnight_utc(now: SystemTime) -> Duration {
    let epoch = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let remaining = 86_400 - (epoch % 86_400);
    Duration::from_secs(remaining)
}

/// Hours and minutes from the current time until UTC midnight.
pub fn current_hours_til_midnight() -> (i64, i64) {
    hours_til_midnight_utc(SystemTime::now())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
    }

    #[test]
    fn at_midnight_is_full_day() {
        // 2024-01-01T00:00:00Z
        let t = ts(1_704_067_200);
        assert_eq!(seconds_until_midnight_utc(t), Duration::from_secs(86_400));
        let (hours, minutes) = hours_til_midnight_utc(t);
        assert_eq!(hours, 24);
        assert_eq!(minutes, 1_440);
    }

    #[test]
    fn near_midnight_is_small() {
        // 2024-01-01T23:31:00Z  -> 29 minutes to midnight
        let t = ts(1_704_067_200 + 23 * 3_600 + 31 * 60);
        let (hours, minutes) = hours_til_midnight_utc(t);
        assert_eq!(hours, 0);
        assert_eq!(minutes, 29);
    }

    #[test]
    fn mid_afternoon_hours_floor_divide() {
        // 2024-01-01T14:00:00Z -> 10 hours remaining
        let t = ts(1_704_067_200 + 14 * 3_600);
        let (hours, minutes) = hours_til_midnight_utc(t);
        assert_eq!(hours, 10);
        assert_eq!(minutes, 600);
    }
}
