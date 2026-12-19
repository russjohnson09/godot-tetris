use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SVG_BODY: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"></svg>\n";

fn temp_dir(test_name: &str) -> PathBuf {
    static COUNTER: Mutex<u32> = Mutex::new(0);
    let ordinal = {
        let mut counter = COUNTER.lock().unwrap_or_else(|e| e.into_inner());
        *counter += 1;
        *counter
    };
    let dir = std::env::temp_dir().join(format!(
        "klondike_update_cards_{test_name}_{}_{ordinal}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| unreachable!("failed to create test dir: {e}"));
    dir
}

fn write_assets_used(dir: &Path, rows: &[(&str, &str)]) -> PathBuf {
    let mut text =
        String::from("# Assets Used\n\n| File | Source | License |\n|------|--------|---------|\n");
    for (filename, url) in rows {
        text.push_str(&format!("| `{filename}` | <{url}> | CC0 |\n"));
    }
    let path = dir.join("ASSETS_USED.MD");
    fs::write(&path, text).unwrap_or_else(|e| unreachable!("failed to write ASSETS_USED.md: {e}"));
    path
}

fn run_bin(args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klondike_update_cards"))
        .args(args)
        .output()
        .unwrap_or_else(|e| unreachable!("failed to run update_cards bin: {e}"))
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn http_response(status_line: &str, extra_headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status_line}\r\nContent-Type: image/svg+xml\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n{body}",
        body.len()
    )
}

struct CannedServer {
    base_url: String,
    request_times: Arc<Mutex<Vec<Instant>>>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl CannedServer {
    fn start(responses: Vec<String>) -> CannedServer {
        let listener = TcpListener::bind("127.0.0.1:0")
            .unwrap_or_else(|e| unreachable!("failed to bind test server: {e}"));
        let addr = listener
            .local_addr()
            .unwrap_or_else(|e| unreachable!("failed to get test server addr: {e}"));
        let request_times = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&request_times);
        let handle = std::thread::spawn(move || {
            for response in responses {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let mut buffer = Vec::new();
                let mut chunk = [0u8; 1024];
                loop {
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(count) => {
                            buffer.extend_from_slice(&chunk[..count]);
                            if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                    }
                }
                recorded
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(Instant::now());
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });
        CannedServer {
            base_url: format!("http://{addr}"),
            request_times,
            handle: Some(handle),
        }
    }

    fn finish(mut self) -> Vec<Instant> {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        self.request_times
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

#[test]
fn dry_run_plans_downloads_without_touching_network_or_disk() {
    let dir = temp_dir("dry_run");
    let cards = dir.join("cards");
    let assets_used = write_assets_used(
        &dir,
        &[
            (
                "Ace_of_Spades.svg",
                "https://upload.wikimedia.org/a/Ace_of_Spades.svg",
            ),
            (
                "10_of_Hearts.svg",
                "https://upload.wikimedia.org/b/10_of_Hearts.svg",
            ),
        ],
    );
    let output = run_bin(&[
        "--dry-run".to_string(),
        "--assets-dir".to_string(),
        cards.display().to_string(),
        "--assets-used".to_string(),
        assets_used.display().to_string(),
    ]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("would download Ace_of_Spades.svg"), "{text}");
    assert!(text.contains("would download 10_of_Hearts.svg"), "{text}");
    assert!(text.contains("2 planned"), "{text}");
    assert!(
        !cards.exists(),
        "dry run must not create the cards directory"
    );
}

#[test]
fn missing_only_skips_existing_cards_in_dry_run() {
    let dir = temp_dir("missing_only");
    let cards = dir.join("cards");
    fs::create_dir_all(&cards).unwrap_or_else(|e| unreachable!("failed to create cards dir: {e}"));
    fs::write(cards.join("Ace_of_Spades.svg"), SVG_BODY)
        .unwrap_or_else(|e| unreachable!("failed to write test card svg: {e}"));
    let assets_used = write_assets_used(
        &dir,
        &[
            (
                "Ace_of_Spades.svg",
                "https://upload.wikimedia.org/a/Ace_of_Spades.svg",
            ),
            (
                "King_of_Clubs.svg",
                "https://upload.wikimedia.org/b/King_of_Clubs.svg",
            ),
        ],
    );
    let output = run_bin(&[
        "--dry-run".to_string(),
        "--missing-only".to_string(),
        "--assets-dir".to_string(),
        cards.display().to_string(),
        "--assets-used".to_string(),
        assets_used.display().to_string(),
    ]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("would skip Ace_of_Spades.svg"), "{text}");
    assert!(text.contains("would download King_of_Clubs.svg"), "{text}");
    assert!(text.contains("1 skipped"), "{text}");
}

#[test]
fn retries_after_429_respecting_retry_after_and_writes_the_svg() {
    let dir = temp_dir("retry_429");
    let cards = dir.join("cards");
    let server = CannedServer::start(vec![
        http_response(
            "429 Too Many Requests",
            "Retry-After: 1\r\n",
            "rate limited",
        ),
        http_response("200 OK", "", SVG_BODY),
    ]);
    let url = format!("{}/Ace_of_Spades.svg", server.base_url);
    let assets_used = write_assets_used(&dir, &[("Ace_of_Spades.svg", &url)]);

    let started = Instant::now();
    let output = run_bin(&[
        "--delay-secs".to_string(),
        "0".to_string(),
        "--max-retries".to_string(),
        "3".to_string(),
        "--assets-dir".to_string(),
        cards.display().to_string(),
        "--assets-used".to_string(),
        assets_used.display().to_string(),
    ]);
    let elapsed = started.elapsed();
    let request_times = server.finish();

    assert!(
        output.status.success(),
        "stdout: {} stderr: {}",
        stdout(&output),
        stderr(&output)
    );
    assert_eq!(request_times.len(), 2, "429 then one retry");
    assert!(
        elapsed >= Duration::from_millis(900),
        "Retry-After: 1 must be waited out, took {elapsed:?}"
    );
    assert_eq!(
        fs::read_to_string(cards.join("Ace_of_Spades.svg"))
            .unwrap_or_else(|e| unreachable!("failed to read test card svg: {e}")),
        SVG_BODY
    );
    let entries = fs::read_dir(&cards).unwrap_or_else(|e| unreachable!("read_dir failed: {e}"));
    let entry_count = entries.count();
    let entry_names = fs::read_dir(&cards)
        .unwrap_or_else(|e| unreachable!("read_dir failed: {e}"))
        .map(|e| e.ok().map(|e| e.file_name()))
        .collect::<Vec<_>>();
    assert!(
        entry_count == 1,
        "no temp files left behind: {:?}",
        entry_names
    );
}

#[test]
fn non_svg_200_response_never_clobbers_an_existing_card() {
    let dir = temp_dir("reject_html");
    let cards = dir.join("cards");
    fs::create_dir_all(&cards).unwrap_or_else(|e| unreachable!("failed to create cards dir: {e}"));
    fs::write(cards.join("Ace_of_Spades.svg"), "ORIGINAL GOOD SVG")
        .unwrap_or_else(|e| unreachable!("failed to write test card svg: {e}"));
    let server = CannedServer::start(vec![
        http_response("200 OK", "", "<html><body>rate limited</body></html>"),
        http_response("200 OK", "", "<html><body>rate limited</body></html>"),
    ]);
    let url = format!("{}/Ace_of_Spades.svg", server.base_url);
    let assets_used = write_assets_used(&dir, &[("Ace_of_Spades.svg", &url)]);

    let output = run_bin(&[
        "--delay-secs".to_string(),
        "0".to_string(),
        "--max-retries".to_string(),
        "1".to_string(),
        "--assets-dir".to_string(),
        cards.display().to_string(),
        "--assets-used".to_string(),
        assets_used.display().to_string(),
    ]);
    let request_times = server.finish();

    assert!(
        !output.status.success(),
        "an HTML error page must fail the run"
    );
    assert_eq!(request_times.len(), 2, "first attempt plus one retry");
    assert_eq!(
        fs::read_to_string(cards.join("Ace_of_Spades.svg"))
            .unwrap_or_else(|e| unreachable!("failed to read test card svg: {e}")),
        "ORIGINAL GOOD SVG"
    );
}

#[test]
fn downloads_are_paced_by_the_configured_delay() {
    let dir = temp_dir("pacing");
    let cards = dir.join("cards");
    let server = CannedServer::start(vec![
        http_response("200 OK", "", SVG_BODY),
        http_response("200 OK", "", SVG_BODY),
    ]);
    let rows = [
        (
            "Ace_of_Spades.svg",
            format!("{}/Ace_of_Spades.svg", server.base_url),
        ),
        (
            "King_of_Clubs.svg",
            format!("{}/King_of_Clubs.svg", server.base_url),
        ),
    ];
    let row_refs: Vec<(&str, &str)> = rows
        .iter()
        .map(|(name, url)| (*name, url.as_str()))
        .collect();
    let assets_used = write_assets_used(&dir, &row_refs);

    let output = run_bin(&[
        "--delay-secs".to_string(),
        "0.3".to_string(),
        "--assets-dir".to_string(),
        cards.display().to_string(),
        "--assets-used".to_string(),
        assets_used.display().to_string(),
    ]);
    let request_times = server.finish();

    assert!(
        output.status.success(),
        "stdout: {} stderr: {}",
        stdout(&output),
        stderr(&output)
    );
    assert_eq!(request_times.len(), 2);
    let gap = request_times[1].duration_since(request_times[0]);
    assert!(
        gap >= Duration::from_millis(250),
        "second download must wait ~0.3s, gap was {gap:?}"
    );
    assert!(cards.join("Ace_of_Spades.svg").is_file());
    assert!(cards.join("King_of_Clubs.svg").is_file());
}

#[test]
fn help_lists_the_five_second_default() {
    let output = run_bin(&["--help".to_string()]);
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("--delay-secs"), "{text}");
    assert!(text.contains("every 5 seconds"), "{text}");
    assert!(text.contains("429"), "{text}");
}
