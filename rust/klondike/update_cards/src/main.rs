//! `klondike_update_cards` — refresh the 52 card SVGs in `godot/board_games_godot3/assets/cards/`.
//!
//! The download list (file name + source URL for every card) is parsed
//! from the table in `docs/ASSETS_USED.MD`, so this binary stays in sync
//! with the documented assets instead of carrying its own copy of the
//! URLs. Downloads are paced — by default at most one card every
//! 5 seconds — and HTTP 429 (rate limited) responses are honoured: the
//! `Retry-After` header is waited out when present, otherwise an
//! exponential backoff is used, and the same card is then retried.

use klondike_core::new_deck;
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime};

const DEFAULT_DELAY: Duration = Duration::from_secs(5);
const DEFAULT_MAX_RETRIES: u32 = 5;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const RATE_LIMIT_MIN_BACKOFF: Duration = Duration::from_secs(30);
const RATE_LIMIT_MAX_BACKOFF: Duration = Duration::from_secs(600);
const TRANSIENT_MIN_BACKOFF: Duration = Duration::from_secs(1);
const TRANSIENT_MAX_BACKOFF: Duration = Duration::from_secs(60);

const USAGE: &str = "Update the shared card SVGs in godot/board_games_godot3/assets/cards/.

Usage (from the repository root):
  cargo run --manifest-path rust/klondike/Cargo.toml -p klondike_update_cards -- [OPTIONS]

The file/URL list is read from docs/ASSETS_USED.MD. By default all 52
cards are re-downloaded, at most one every 5 seconds. On HTTP 429 the
tool waits out the Retry-After header (or backs off exponentially when
there is none) and retries the same card; downloaded SVGs are validated
and written atomically, so a failed download never clobbers a good card.

Options:
  --delay-secs <f>     Minimum seconds between downloads (default: 5).
                       Use 0 only against a local/test server.
  --max-retries <n>    Retries per card after the first attempt (default: 5).
                       Exhausting retries on a 429 aborts the run so the
                       remaining cards do not hammer a rate-limited host;
                       rerun with --missing-only to resume.
  --timeout-secs <f>   Per-request timeout in seconds (default: 30).
  --missing-only       Skip cards whose SVG already exists and is non-empty.
  --dry-run            Print what would be downloaded; touch nothing.
  --only <name>        Only this card (repeatable, comma-separated allowed,
                       .svg suffix optional), e.g. --only Ace_of_Spades.
                       Bare positional names mean the same thing.
  --assets-dir <path>  Cards directory (default: godot/board_games_godot3/assets/cards).
  --assets-used <path> Asset table to parse (default: rust/klondike/docs/ASSETS_USED.MD).
  -h, --help           Show this help.

Exit status: 0 = every selected card is up to date, 1 = some downloads
failed, 2 = bad arguments or setup error.
";

#[derive(Debug)]
pub struct CardSource {
    pub filename: String,
    pub url: String,
}

#[derive(Debug)]
pub struct Config {
    pub assets_dir: PathBuf,
    pub assets_used: PathBuf,
    pub delay: Duration,
    pub max_retries: u32,
    pub timeout: Duration,
    pub missing_only: bool,
    pub dry_run: bool,
    pub only: Vec<String>,
}

impl Default for Config {
    fn default() -> Config {
        let klondike_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("rust/klondike"));
        let repo_root = klondike_dir
            .parent()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        Config {
            assets_dir: repo_root.join("godot/board_games_godot3/assets/cards"),
            assets_used: klondike_dir.join("docs/ASSETS_USED.MD"),
            delay: DEFAULT_DELAY,
            max_retries: DEFAULT_MAX_RETRIES,
            timeout: DEFAULT_TIMEOUT,
            missing_only: false,
            dry_run: false,
            only: Vec::new(),
        }
    }
}

pub struct RunSummary {
    pub selected: usize,
    pub downloaded: usize,
    pub skipped: usize,
    pub planned: usize,
    pub failed: Vec<String>,
    pub aborted_rate_limit: bool,
}

enum CardOutcome {
    Downloaded(usize),
    Failed(String),
    RateLimitedAbort(String),
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let config = match parse_args(&args) {
        Ok(config) => config,
        Err(message) => {
            eprintln!("error: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&config) {
        Ok(summary) => {
            println!(
                "Done: {} downloaded, {} skipped (already present), {} planned, {} failed \
                 ({} selected).",
                summary.downloaded,
                summary.skipped,
                summary.planned,
                summary.failed.len(),
                summary.selected
            );
            if summary.failed.is_empty() {
                let _ = std::io::stdout().flush();
                ExitCode::SUCCESS
            } else {
                for failure in &summary.failed {
                    eprintln!("FAILED: {failure}");
                }
                ExitCode::FAILURE
            }
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

pub fn parse_args(args: &[String]) -> Result<Config, String> {
    let mut config = Config::default();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        let (flag, inline_value) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => {
                (flag.to_string(), Some(value.to_string()))
            }
            _ => (arg.clone(), None),
        };
        let take_value = |flag: &str, index: &mut usize| -> Result<String, String> {
            if let Some(value) = &inline_value {
                return Ok(value.clone());
            }
            *index += 1;
            args.get(*index)
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--assets-dir" => {
                config.assets_dir = PathBuf::from(take_value("--assets-dir", &mut index)?)
            }
            "--assets-used" => {
                config.assets_used = PathBuf::from(take_value("--assets-used", &mut index)?)
            }
            "--delay-secs" | "--delay" | "--interval-secs" => {
                let value = take_value("--delay-secs", &mut index)?;
                config.delay = parse_seconds(&value, "--delay-secs")?;
            }
            "--timeout-secs" => {
                let value = take_value("--timeout-secs", &mut index)?;
                let seconds = parse_seconds(&value, "--timeout-secs")?;
                if seconds.is_zero() {
                    return Err("--timeout-secs must be greater than 0".to_string());
                }
                config.timeout = seconds;
            }
            "--max-retries" => {
                let value = take_value("--max-retries", &mut index)?;
                config.max_retries = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("--max-retries needs a whole number, got {value:?}"))?;
            }
            "--missing-only" | "--skip-existing" => config.missing_only = true,
            "--dry-run" => config.dry_run = true,
            "--only" => {
                let value = take_value("--only", &mut index)?;
                push_only(&mut config.only, &value);
            }
            _ if flag.starts_with('-') => {
                return Err(format!("unknown option {flag:?} (try --help)"));
            }
            _ => push_only(&mut config.only, &flag),
        }
        index += 1;
    }
    Ok(config)
}

fn parse_seconds(value: &str, flag: &str) -> Result<Duration, String> {
    let seconds: f64 = value
        .trim()
        .parse()
        .map_err(|_| format!("{flag} needs a number of seconds, got {value:?}"))?;
    if !seconds.is_finite() || seconds < 0.0 {
        return Err(format!(
            "{flag} must be a finite, non-negative number, got {value:?}"
        ));
    }
    Ok(Duration::from_secs_f64(seconds))
}

fn push_only(only: &mut Vec<String>, value: &str) {
    for part in value.split(',') {
        let part = part.trim();
        if !part.is_empty() {
            only.push(part.to_string());
        }
    }
}

pub fn normalize_card_name(name: &str) -> String {
    let trimmed = name.trim().trim_matches('`');
    let without_suffix = match trimmed
        .strip_suffix(".svg")
        .or_else(|| trimmed.strip_suffix(".SVG"))
    {
        Some(stem) => stem,
        None => trimmed,
    };
    without_suffix.to_ascii_lowercase()
}

pub fn matches_only(filename: &str, only: &[String]) -> bool {
    only.is_empty()
        || only
            .iter()
            .any(|wanted| normalize_card_name(wanted) == normalize_card_name(filename))
}

pub fn parse_assets_used(text: &str) -> Result<Vec<CardSource>, String> {
    let mut sources = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (line_index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = trimmed.split('|').map(str::trim).collect();
        if cells.len() < 4 {
            continue;
        }
        let filename = cells[1].trim_matches('`').trim();
        if !filename.to_ascii_lowercase().ends_with(".svg") {
            continue;
        }
        if !seen.insert(filename.to_string()) {
            return Err(format!(
                "duplicate entry for {filename} in the asset table (line {})",
                line_index + 1
            ));
        }
        let url = extract_url(cells[2]).ok_or_else(|| {
            format!(
                "no http(s) URL for {filename} in the asset table (line {})",
                line_index + 1
            )
        })?;
        sources.push(CardSource {
            filename: filename.to_string(),
            url,
        });
    }
    Ok(sources)
}

fn extract_url(cell: &str) -> Option<String> {
    let cell = cell.trim();
    if let Some(inner) = cell.strip_prefix('<').and_then(|c| c.strip_suffix('>')) {
        return Some(inner.trim().to_string());
    }
    cell.split_whitespace()
        .find(|token| token.starts_with("http://") || token.starts_with("https://"))
        .map(|token| token.trim_matches(|c| c == '<' || c == '>').to_string())
}

pub fn deck_svg_filenames() -> HashSet<String> {
    new_deck().iter().map(|card| card.svg_filename()).collect()
}

pub fn parse_retry_after(value: &str, now: SystemTime) -> Option<Duration> {
    let value = value.trim();
    if let Ok(secs) = value.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    let target = parse_http_date(value)?;
    Some(target.duration_since(now).unwrap_or(Duration::ZERO))
}

pub fn retry_after_header(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let value = headers.get(reqwest::header::RETRY_AFTER)?.to_str().ok()?;
    parse_retry_after(value, SystemTime::now())
}

pub fn retry_delay(
    status: Option<u16>,
    retry_after: Option<Duration>,
    attempt: u32,
    pacing: Duration,
) -> Duration {
    if let Some(retry_after) = retry_after {
        return retry_after;
    }
    let rate_limited = status == Some(429);
    let base = if rate_limited {
        pacing.max(RATE_LIMIT_MIN_BACKOFF)
    } else {
        pacing.max(TRANSIENT_MIN_BACKOFF)
    };
    let cap = if rate_limited {
        RATE_LIMIT_MAX_BACKOFF
    } else {
        TRANSIENT_MAX_BACKOFF
    };
    let multiplier = 1u32.checked_shl(attempt.min(10)).unwrap_or(u32::MAX);
    base.saturating_mul(multiplier).min(cap)
}

pub fn pacing_remaining(elapsed: Duration, delay: Duration) -> Duration {
    delay.saturating_sub(elapsed)
}

pub fn is_svg(bytes: &[u8]) -> bool {
    let without_bom = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let mut index = 0;
    while index < without_bom.len() && without_bom[index].is_ascii_whitespace() {
        index += 1;
    }
    let head = &without_bom[index..];
    head.starts_with(b"<?xml") || head.len() >= 4 && head[..4].eq_ignore_ascii_case(b"<svg")
}

pub fn usable_existing_file(path: &Path) -> bool {
    fs::metadata(path)
        .map(|meta| meta.is_file() && meta.len() > 0)
        .unwrap_or(false)
}

fn atomic_write(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    let file_name = dest
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "card.svg".to_string());
    let tmp = dest.with_file_name(format!("{file_name}.tmp"));
    let write_result = (|| -> Result<(), String> {
        let mut file = fs::File::create(&tmp)
            .map_err(|err| format!("cannot create {}: {err}", tmp.display()))?;
        file.write_all(bytes)
            .map_err(|err| format!("cannot write {}: {err}", tmp.display()))?;
        file.sync_all()
            .map_err(|err| format!("cannot flush {}: {err}", tmp.display()))?;
        match fs::rename(&tmp, dest) {
            Ok(()) => Ok(()),
            Err(first_err) => {
                let _ = fs::remove_file(dest);
                fs::rename(&tmp, dest).map_err(|_| {
                    format!(
                        "cannot move {} into place as {}: {first_err}",
                        tmp.display(),
                        dest.display()
                    )
                })
            }
        }
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write_result
}

pub fn run(config: &Config) -> Result<RunSummary, String> {
    let text = fs::read_to_string(&config.assets_used).map_err(|err| {
        format!(
            "cannot read {} ({err}); pass --assets-used <path> or run from the repository root",
            config.assets_used.display()
        )
    })?;
    let sources = parse_assets_used(&text)?;
    if sources.is_empty() {
        return Err(format!(
            "no card SVGs found in {} (expected a table with one .svg row per card)",
            config.assets_used.display()
        ));
    }
    warn_about_mismatches(&sources);

    let selected: Vec<&CardSource> = sources
        .iter()
        .filter(|source| matches_only(&source.filename, &config.only))
        .collect();
    if selected.is_empty() {
        return Err(format!(
            "no cards match --only {:?}; names look like Ace_of_Spades or 10_of_Hearts",
            config.only
        ));
    }

    let mut summary = RunSummary {
        selected: selected.len(),
        downloaded: 0,
        skipped: 0,
        planned: 0,
        failed: Vec::new(),
        aborted_rate_limit: false,
    };

    if config.dry_run {
        for source in &selected {
            let dest = config.assets_dir.join(&source.filename);
            if config.missing_only && usable_existing_file(&dest) {
                summary.skipped += 1;
                println!("would skip {} (already present)", source.filename);
            } else {
                summary.planned += 1;
                println!("would download {} <- {}", source.filename, source.url);
            }
        }
        return Ok(summary);
    }

    fs::create_dir_all(&config.assets_dir)
        .map_err(|err| format!("cannot create {}: {err}", config.assets_dir.display()))?;
    let client = reqwest::blocking::Client::builder()
        .timeout(config.timeout)
        .user_agent(concat!(
            "klondike-update-cards/",
            env!("CARGO_PKG_VERSION"),
            " (klondike solitaire card asset updater)"
        ))
        .build()
        .map_err(|err| format!("cannot build HTTP client: {err}"))?;

    if config.delay > Duration::ZERO {
        println!(
            "Downloading {} cards, at most one every {:.3?} (plus transfer time)...",
            selected.len(),
            config.delay
        );
    }

    let mut last_request: Option<Instant> = None;
    for (index, source) in selected.iter().enumerate() {
        let dest = config.assets_dir.join(&source.filename);
        if config.missing_only && usable_existing_file(&dest) {
            summary.skipped += 1;
            println!(
                "[{}/{}] {} skipped (already present)",
                index + 1,
                selected.len(),
                source.filename
            );
            continue;
        }
        print!(
            "[{}/{}] {} ... ",
            index + 1,
            selected.len(),
            source.filename
        );
        let _ = std::io::stdout().flush();
        match fetch_card(&client, source, &dest, config, &mut last_request) {
            CardOutcome::Downloaded(bytes) => {
                summary.downloaded += 1;
                println!("ok ({bytes} bytes)");
            }
            CardOutcome::Failed(message) => {
                summary
                    .failed
                    .push(format!("{}: {message}", source.filename));
                println!("FAILED ({message})");
            }
            CardOutcome::RateLimitedAbort(message) => {
                summary
                    .failed
                    .push(format!("{}: {message}", source.filename));
                summary.aborted_rate_limit = true;
                println!("FAILED ({message})");
                eprintln!(
                    "Aborting after a 429 with retries exhausted; {} not attempted. \
                     Rerun with --missing-only to resume once the rate limit lifts.",
                    selected.len() - index - 1
                );
                break;
            }
        }
    }
    Ok(summary)
}

fn warn_about_mismatches(sources: &[CardSource]) {
    let expected = deck_svg_filenames();
    let listed: HashSet<&str> = sources
        .iter()
        .map(|source| source.filename.as_str())
        .collect();
    let missing: Vec<&String> = expected
        .iter()
        .filter(|name| !listed.contains(name.as_str()))
        .collect();
    let extra: Vec<&str> = sources
        .iter()
        .map(|source| source.filename.as_str())
        .filter(|name| !expected.contains(*name))
        .collect();
    if !missing.is_empty() {
        eprintln!(
            "warning: {} deck cards are missing from the asset table: {}",
            missing.len(),
            missing
                .iter()
                .map(|name| name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !extra.is_empty() {
        eprintln!(
            "warning: asset table lists files that are not deck cards: {}",
            extra.join(", ")
        );
    }
}

fn fetch_card(
    client: &reqwest::blocking::Client,
    source: &CardSource,
    dest: &Path,
    config: &Config,
    last_request: &mut Option<Instant>,
) -> CardOutcome {
    let mut attempt: u32 = 0;
    loop {
        if let Some(started) = *last_request {
            let wait = pacing_remaining(started.elapsed(), config.delay);
            if !wait.is_zero() {
                std::thread::sleep(wait);
            }
        }
        *last_request = Some(Instant::now());

        let response = match client.get(&source.url).send() {
            Ok(response) => response,
            Err(err) => {
                if attempt >= config.max_retries {
                    return CardOutcome::Failed(format!(
                        "request failed after {} attempts: {err}",
                        attempt + 1
                    ));
                }
                let wait = retry_delay(None, None, attempt, config.delay);
                eprintln!("\n  request error ({err}); retrying in {wait:.3?}...");
                if !wait.is_zero() {
                    std::thread::sleep(wait);
                }
                attempt += 1;
                continue;
            }
        };

        let status = response.status();
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let wait = retry_delay(
                Some(429),
                retry_after_header(response.headers()),
                attempt,
                config.delay,
            );
            if attempt >= config.max_retries {
                return CardOutcome::RateLimitedAbort(format!(
                    "HTTP 429 (rate limited) after {} attempts; last told to wait {wait:.3?}",
                    attempt + 1
                ));
            }
            eprintln!(
                "\n  HTTP 429 rate limited; waiting {wait:.3?} before retrying {}...",
                source.filename
            );
            if !wait.is_zero() {
                std::thread::sleep(wait);
            }
            attempt += 1;
            continue;
        }

        if status.is_success() {
            return match response.bytes() {
                Ok(bytes) if is_svg(&bytes) => match atomic_write(dest, &bytes) {
                    Ok(()) => CardOutcome::Downloaded(bytes.len()),
                    Err(message) => CardOutcome::Failed(message),
                },
                Ok(bytes) => {
                    if attempt >= config.max_retries {
                        CardOutcome::Failed(format!(
                            "response was {} bytes but is not an SVG (kept existing file)",
                            bytes.len()
                        ))
                    } else {
                        let wait = retry_delay(None, None, attempt, config.delay);
                        eprintln!("\n  response is not an SVG; retrying in {wait:.3?}...");
                        if !wait.is_zero() {
                            std::thread::sleep(wait);
                        }
                        attempt += 1;
                        continue;
                    }
                }
                Err(err) => {
                    if attempt >= config.max_retries {
                        CardOutcome::Failed(format!(
                            "cannot read response body after {} attempts: {err}",
                            attempt + 1
                        ))
                    } else {
                        let wait = retry_delay(None, None, attempt, config.delay);
                        eprintln!(
                            "\n  cannot read response body ({err}); retrying in {wait:.3?}..."
                        );
                        if !wait.is_zero() {
                            std::thread::sleep(wait);
                        }
                        attempt += 1;
                        continue;
                    }
                }
            };
        }

        if status.is_server_error() && attempt < config.max_retries {
            let wait = retry_delay(Some(status.as_u16()), None, attempt, config.delay);
            eprintln!("\n  HTTP {status}; retrying in {wait:.3?}...");
            if !wait.is_zero() {
                std::thread::sleep(wait);
            }
            attempt += 1;
            continue;
        }

        return CardOutcome::Failed(format!("HTTP {status}"));
    }
}

fn parse_http_date(value: &str) -> Option<SystemTime> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let mut parts: Vec<&str> = value
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect();
    if !parts.is_empty() && WEEKDAYS.iter().any(|d| d.eq_ignore_ascii_case(parts[0])) {
        parts.remove(0);
    }
    if parts.len() != 5 {
        return None;
    }
    let day: i64 = parts[0].parse().ok()?;
    let month = MONTHS
        .iter()
        .position(|m| m.eq_ignore_ascii_case(parts[1]))? as i64
        + 1;
    let year: i64 = parts[2].parse().ok()?;
    let time: Vec<&str> = parts[3].split(':').collect();
    if time.len() != 3 {
        return None;
    }
    let hour: i64 = time[0].parse().ok()?;
    let minute: i64 = time[1].parse().ok()?;
    let second: i64 = time[2].parse().ok()?;
    let days = days_from_civil(year, month, day);
    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second;
    if seconds < 0 {
        return None;
    }
    Some(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds as u64))
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month <= 2 { month + 9 } else { month - 3 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_TABLE: &str = "\
# Assets Used

| File | Source | License |
|------|--------|---------|
| `Ace_of_Spades.svg` | <https://upload.wikimedia.org/wikipedia/commons/c/c0/Ace_of_Spades.svg> | CC0 |
| `10_of_Hearts.svg` | https://upload.wikimedia.org/wikipedia/commons/4/41/10_of_Hearts.svg | CC0 |
| `not-a-card-row` | no url here | CC0 |
";

    #[test]
    fn parses_asset_table_rows_and_skips_non_card_rows() {
        let Ok(sources) = parse_assets_used(SAMPLE_TABLE) else {
            unreachable!("asset table parses")
        };
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].filename, "Ace_of_Spades.svg");
        assert_eq!(
            sources[0].url,
            "https://upload.wikimedia.org/wikipedia/commons/c/c0/Ace_of_Spades.svg"
        );
        assert_eq!(sources[1].filename, "10_of_Hearts.svg");
        assert!(sources[1].url.starts_with("https://upload.wikimedia.org/"));
    }

    #[test]
    fn duplicate_table_rows_are_an_error() {
        let text =
            format!("{SAMPLE_TABLE}| `Ace_of_Spades.svg` | <https://example.com/a.svg> | CC0 |\n");
        let Err(err) = parse_assets_used(&text) else {
            unreachable!("duplicate row must error")
        };
        assert!(err.contains("duplicate"), "{err}");
    }

    #[test]
    fn retry_after_accepts_delta_seconds_and_http_dates() {
        let epoch = SystemTime::UNIX_EPOCH;
        assert_eq!(
            parse_retry_after(" 120 ", epoch),
            Some(Duration::from_secs(120))
        );
        assert_eq!(parse_retry_after("0", epoch), Some(Duration::ZERO));
        assert_eq!(
            parse_retry_after("Thu, 01 Jan 1970 00:01:00 GMT", epoch),
            Some(Duration::from_secs(60))
        );
        assert_eq!(
            parse_retry_after(
                "Thu, 01 Jan 1970 00:00:00 GMT",
                epoch + Duration::from_secs(5)
            ),
            Some(Duration::ZERO)
        );
        assert_eq!(parse_retry_after("soon-ish", epoch), None);
    }

    #[test]
    fn retry_delay_prefers_retry_after_then_backs_off() {
        let pacing = Duration::from_secs(5);
        assert_eq!(
            retry_delay(Some(429), Some(Duration::from_secs(600)), 0, pacing),
            Duration::from_secs(600)
        );
        assert_eq!(
            retry_delay(Some(429), None, 0, pacing),
            Duration::from_secs(30)
        );
        assert_eq!(
            retry_delay(Some(429), None, 1, pacing),
            Duration::from_secs(60)
        );
        assert_eq!(
            retry_delay(Some(429), None, 9, pacing),
            Duration::from_secs(600)
        );
        assert_eq!(
            retry_delay(Some(503), None, 0, pacing),
            Duration::from_secs(5)
        );
        assert_eq!(
            retry_delay(None, None, 2, Duration::ZERO),
            Duration::from_secs(4)
        );
        assert_eq!(
            retry_delay(None, None, 99, Duration::ZERO),
            Duration::from_secs(60)
        );
    }

    #[test]
    fn detects_svgs_and_rejects_error_pages() {
        assert!(is_svg(b"<?xml version=\"1.0\"?><svg></svg>"));
        assert!(is_svg(
            b" \n<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"
        ));
        assert!(is_svg(&[0xEF, 0xBB, 0xBF, b'<', b's', b'v', b'g', b'>']));
        assert!(!is_svg(b"<html><body>Too Many Requests</body></html>"));
        assert!(!is_svg(b""));
        assert!(!is_svg(b"not xml at all"));
    }

    #[test]
    fn pacing_waits_only_for_the_unused_part_of_the_delay() {
        assert_eq!(
            pacing_remaining(Duration::from_secs(2), Duration::from_secs(5)),
            Duration::from_secs(3)
        );
        assert_eq!(
            pacing_remaining(Duration::from_secs(9), Duration::from_secs(5)),
            Duration::ZERO
        );
        assert_eq!(
            pacing_remaining(Duration::ZERO, Duration::ZERO),
            Duration::ZERO
        );
    }

    #[test]
    fn only_filtering_is_case_and_suffix_insensitive() {
        assert!(matches_only("Ace_of_Spades.svg", &[]));
        assert!(matches_only(
            "Ace_of_Spades.svg",
            &["ace_of_spades".to_string()]
        ));
        assert!(matches_only(
            "Ace_of_Spades.svg",
            &["Ace_of_Spades.svg".to_string()]
        ));
        assert!(!matches_only(
            "Ace_of_Spades.svg",
            &["10_of_Hearts".to_string()]
        ));
    }

    #[test]
    fn argument_parsing_defaults_to_five_seconds() {
        let Ok(config) = parse_args(&[]) else {
            unreachable!("defaults should parse")
        };
        assert_eq!(config.delay, Duration::from_secs(5));
        assert_eq!(config.max_retries, DEFAULT_MAX_RETRIES);
        assert!(!config.missing_only && !config.dry_run);

        let Ok(config) = parse_args(&[
            "--delay-secs".to_string(),
            "0".to_string(),
            "--missing-only".to_string(),
            "--only=Ace_of_Spades,10_of_Hearts".to_string(),
            "King_of_Clubs".to_string(),
        ]) else {
            unreachable!("options should parse")
        };
        assert_eq!(config.delay, Duration::ZERO);
        assert!(config.missing_only);
        assert_eq!(config.only.len(), 3);

        assert!(
            parse_args(&["--nonsense".to_string()])
                .err()
                .is_some_and(|err| err.contains("unknown"))
        );
        assert!(parse_args(&["--delay-secs".to_string(), "-1".to_string()]).is_err());
    }

    #[test]
    fn deck_expectation_covers_all_52_cards_once() {
        assert_eq!(deck_svg_filenames().len(), 52);
    }

    #[test]
    fn real_asset_table_lists_every_deck_card() {
        let Ok(text) = fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../docs/ASSETS_USED.MD"
        )) else {
            unreachable!("asset table exists")
        };
        let Ok(sources) = parse_assets_used(&text) else {
            unreachable!("asset table parses")
        };
        let listed: HashSet<&str> = sources.iter().map(|s| s.filename.as_str()).collect();
        // Verify all 52 deck card filenames appear in the asset table.
        // The doc also lists alternative card backs (Back01-Back04), so we only
        // assert subset coverage rather than exact count match.
        for filename in deck_svg_filenames() {
            let filename_str = filename.as_str();
            assert!(
                listed.contains(filename_str),
                "deck SVG filename {filename} missing from asset table"
            );
        }
    }
}
