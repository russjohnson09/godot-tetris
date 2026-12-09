# Security Summary - rust/openrouter_chat

## Overview
Security review of the `openrouter_chat` Rust application (Cargo project at `rust/openrouter_chat/`).

## Identified Security Concerns

### 1. API Key Exposure via Environment Variables (Medium)
- **Location**: `src/main.rs:57` - `std::env::var("OPENROUTER_API_KEY").ok()`
- **Issue**: API key loaded from environment variable or `.env` file via `dotenvy`. While `.gitignore` excludes `.env`, the key remains in the process environment accessible via `/proc/<pid>/environ` or `ps aux` on some systems.
- **Mitigation**: Use a secure secrets manager or keyring instead of env vars. At minimum, document that `.env` must not be committed.

### 2. Missing HTTP Request Timeout (Medium)
- **Location**: `src/main.rs:59` - `Client::new()`
- **Issue**: Default `reqwest::Client` has no timeout. Network failures can hang the application indefinitely.
- **Mitigation**: Configure client with timeout: `Client::builder().timeout(Duration::from_secs(30)).build()?`

### 3. No Input Validation/Sanitization (Low)
- **Location**: `src/main.rs:94-98` - User input directly embedded in request JSON
- **Issue**: Raw user input sent to API without validation. Could enable prompt injection attacks against the LLM.
- **Mitigation**: Implement input length limits, sanitize special characters, or add content filtering.

### 4. Hardcoded API Endpoint (Low)
- **Location**: `src/main.rs:101` - `"https://openrouter.ai/api/v1/chat/completions"`
- **Issue**: Endpoint is hardcoded. While HTTPS is used with standard TLS verification, there's no certificate pinning or alternative endpoint configuration.
- **Mitigation**: Make endpoint configurable via env var for flexibility.

### 5. Error Information Leakage (Low)
- **Location**: `src/main.rs:86-124` - `send_message()` returns detailed error variants
- **Issue**: Error messages may contain sensitive details (e.g., network internals, partial responses) if propagated to logs.
- **Mitigation**: Sanitize errors before logging/displaying; use generic user-facing messages.

### 6. No Rate Limiting (Low)
- **Issue**: Application makes unbounded requests to OpenRouter API. Could hit rate limits or cause unexpected charges.
- **Mitigation**: Implement client-side rate limiting or respect `Retry-After` headers.

### 7. Dependency Security (Informational)
- **Dependencies**: `reqwest 0.12`, `serde 1`, `dotenvy 0.15`, `ggez 0.10`
- **Status**: All dependencies are widely used crates. Run `cargo audit` periodically to check for known vulnerabilities.

## Current Mitigations in Place
- ✅ `.gitignore` excludes `.env` file
- ✅ HTTPS used for API communication (reqwest default TLS)
- ✅ `error_for_status()` validates HTTP response codes
- ✅ API key not logged or printed (only used in Authorization header)

## Recommendations Priority
1. **High**: Add HTTP timeout to `Client`
2. **Medium**: Document `.env` security requirements in README
3. **Medium**: Consider using OS keyring for API key storage
4. **Low**: Add input length limits
5. **Low**: Make API endpoint configurable
6. **Ongoing**: Run `cargo audit` in CI

## Files Reviewed
- `src/main.rs` (245 lines)
- `Cargo.toml` (11 lines)
- `README.md` (70 lines)
- `.gitignore` (root)