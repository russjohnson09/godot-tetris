# Tech Debt Review — rust/openrouter_chat

Plan only: this document diagnoses the disorganization and proposes a
reorganization + documentation plan. No code was restructured as part of
writing it; each phase below is a separate, later task.

## 1. Current state

```
rust/openrouter_chat/
├── Cargo.toml            # edition 2024, reqwest + ggez 0.9 + patched ggegui 0.4
├── Cargo.lock
├── README.md             # stale: describes the old terminal-only version
├── SECURITY_SUMMARY.MD   # stale line numbers / already-fixed recommendations
├── CARGO_AUDIT.MD        # raw `cargo audit` dump, no date or triage
├── ggegui/               # vendored copy, patched in via [patch.crates-io]
│   ├── Cargo.toml        # local edit: ggez default-features = false
│   ├── Cargo.toml.orig   # upstream original, purpose undocumented
│   ├── readme.md, rustfmt.toml
│   └── src/{lib,input,painter}.rs
└── src/
    └── main.rs           # 363 lines: everything (see §2)
```

No `lib.rs`, no modules, no tests (`grep "#[test]"` finds none), no
`.env.example`, no architecture/design doc.

## 2. Diagnosis: one file, six jobs

`src/main.rs` interleaves unrelated concerns, so any change forces reading
the whole file and nothing is unit-testable in isolation:

| Lines (at review) | Concern | Problem |
|---|---|---|
| 16–41 | API wire types (`ChatMessage`, `ChatRequest`, `ChatResponse`, …) | Mixed into the binary; `role` is a bare `String` |
| 54–79 | `RateLimiter` | Testable logic buried in UI file |
| 81–92 | `sanitize_input` | Pure function, no tests |
| 94–156 | `parse_retry_after` / `parse_http_date` / `days_from_civil` (~60 lines of date math) | Pure functions, no tests, hardest code in the file to review |
| 159–252 | `ChatApp::new` (`.env`, env vars, client, hardcoded model list) + `send_message` (blocking HTTP, retry, sleeps) | Networking + config + state in one struct |
| 255–363 | ggez `EventHandler`, egui layout, `main()` | UI calls blocking network code directly |

Concrete consequences:

- **God struct.** `ChatApp` (43–52) holds the GUI, HTTP client, API key,
  model list, conversation, input buffer, and rate limiter. It needs a
  ggez `Context` to construct, so config/client logic cannot be tested
  without a window.
- **UI freezes on network.** `send_message()` runs on the UI thread from
  `update()` and can `thread::sleep` in the rate limiter (74) and for the
  whole `Retry-After` period (235). Window stops responding; there is no
  "sending"/error state in the UI — failures only go to `eprintln!` (305).
- **Input is lost on failure.** `self.input.clear()` (204) runs *before*
  the request is sent, so a failed send discards the user's message.
- **Scattered config / magic values.** Default model literal repeated
  (164, 173), model list hardcoded (172–178), endpoint hardcoded (217),
  `MAX_INPUT_LENGTH` inside a function (197), 30 s timeout / 200 ms rate
  limit / 800×600 window spread out. Failures are silent:
  `Client::builder()…unwrap_or_else(|_| Client::new())` (170) quietly
  drops the timeout on error.
- **Error handling is console-only.** `Box<dyn Error>` up to an
  `eprintln!`; the user sees nothing.

### Vendored `ggegui/`

`Cargo.toml:14-15` patches crates.io `ggegui` to the local copy, which
differs from `Cargo.toml.orig` only by `default-features = false` on ggez.
Nothing documents *why* it is vendored, where it came from, its license,
or how to re-sync it — so it will silently drift from upstream. Decide
explicitly (keep patched-vendored with a note, or go back to crates.io)
and record it; see §4.

### Documentation has rotted

- `README.md` describes a terminal CLI (`cargo run --bin`, one-shot
  "Hello, OpenRouter!" request, only `reqwest`/`serde` listed). The app
  is now a ggez GUI using `dotenvy`, `ggez`, and `ggegui`; there is no
  `.env` file, GUI, model-dropdown, timeout, sanitization, or
  rate-limiting documentation.
- `SECURITY_SUMMARY.MD` cites old line numbers and `ggez 0.10`
  (actual: 0.9), and still lists timeout/input-limits/rate-limiting as
  open recommendations although they were implemented afterwards.
- `CARGO_AUDIT.MD` is an undated raw dump (transitive `zip`/`paste`
  findings via ggez) with no triage — are they accepted, ignored, or
  actionable? Nobody can tell.
- Mixed casing (`README.md` vs `*.MD`), and task docs at project root
  are not linked from the README.

## 3. Reorganization plan

Goal: same binary, same behaviour, same dependencies — just split by
concern so each piece is readable and testable. No async rewrite, no new
crates, no renames of the binary/window ("chat") as part of the moves.

Target layout (flat modules; the project is small, avoid deep nesting):

```
src/
├── main.rs        # thin entry only: load config, build app, run event loop
├── lib.rs         # re-exports modules so they are testable / documented
├── config.rs      # Config::from_env(); consts: DEFAULT_MODEL, API_URL,
│                  #   MAX_INPUT_LENGTH, REQUEST_TIMEOUT, default_models()
├── api.rs         # wire types (ChatMessage/Role, ChatRequest/Response)
│                  #   + OpenRouterClient { client, api_key, endpoint,
│                  #   rate_limiter } with send(&messages, model)
├── rate_limit.rs  # RateLimiter
├── retry_after.rs # parse_retry_after, parse_http_date, days_from_civil
├── sanitize.rs    # sanitize_input (+ length validation moved from send_message)
└── app.rs         # ChatApp state + ggez EventHandler + egui layout only;
                   #   delegates networking to OpenRouterClient
```

Movement map (current → destination), done in order so every step compiles:

1. **Safety net first.** Add `#[cfg(test)]` unit tests around the pure
   functions *as they are* (`sanitize_input` strips control chars;
   `parse_retry_after` delta-seconds and HTTP-date forms; `days_from_civil`
   known dates; `RateLimiter` spacing). These pin behaviour before moving.
2. **Pure logic out.** Move `sanitize.rs`, `retry_after.rs`,
   `rate_limit.rs` verbatim; tests move with them.
3. **Config out.** `config.rs` owns `.env`/env loading and all constants
   and the default model list; `ChatApp::new` becomes
   `ChatApp::new(ctx, Config)`. Decide the silent `Client::new()` fallback
   (170) explicitly — propagate the error instead of dropping the timeout.
4. **API out.** Wire types + `OpenRouterClient::send()` take
   `&[ChatMessage]`/`model` and return the assistant text; `ChatApp` keeps
   conversation/input state and calls it. `send_message`'s UI-field
   coupling (`self.input`) ends here.
5. **UI isolated.** `app.rs` keeps only egui layout + event forwarding;
   `main.rs` shrinks to window setup + run. Add `lib.rs`.
6. **Follow-up (separate tasks, not moves):** surface errors in the UI
   instead of `eprintln!`; don't clear input until a send succeeds; move
   blocking HTTP + `Retry-After` sleep off the UI thread
   (worker thread + channel, or async) with a visible sending state.

## 4. Documentation plan

| Doc | Path | Contents / fix |
|---|---|---|
| This review | `TECH_DEBT_REVIEW.MD` (this file) | Diagnosis, target layout, phase order |
| README rewrite | `README.md` | GUI usage (model dropdown, input + Enter/Send), build/run, `.env` setup, env-var table incl. defaults, correct dependency list; link every other doc |
| Architecture | `ARCHITECTURE.MD` (new) | Module map (§3), data flow UI → client → OpenRouter, known limitation: blocking calls on UI thread until phase 6 |
| Env template | `.env.example` (new) | `OPENROUTER_API_KEY=`, `OPENROUTER_MODEL=` with comments; README points to it |
| Security refresh | `SECURITY_SUMMARY.MD` | Update/remove stale line refs (reference module/function names instead), mark timeout/sanitize/rate-limit items done, keep open items (key storage, endpoint config) |
| Audit process | `CARGO_AUDIT.MD` | Replace raw dump with dated triage: findings, severity, transitive-via-ggez note, accept/ignore/fix decision; re-run per release |
| Vendored note | `ggegui/VENDORED.MD` (new) or README section | Upstream source/version, the one-line `default-features` diff vs `Cargo.toml.orig`, license, how to re-sync or drop the patch |
| Dev requirements | README section or `CONTRIBUTING.MD` | Rust edition 2024 toolchain, `cargo check --tests` / `cargo test` / `cargo clippy` / `cargo fmt`, ggez system dependencies |
| Rustdoc | in-code `///` on `Config`, `OpenRouterClient`, `RateLimiter`, parsers | Behaviour contracts (e.g. Retry-After forms, sanitize rules) next to the code; `cargo doc` should be clean |
| Changelog | `CHANGELOG.MD` (new, optional) | One entry per completed BOT_TASKS item affecting this crate |

Rule of thumb: stop citing line numbers in docs (they rot, as
`SECURITY_SUMMARY.MD` shows) — cite module + function names.

## 5. Verification per phase

After each move: `cargo check --tests`, `cargo test` (new unit tests),
`cargo clippy`, `cargo fmt --check`, plus a manual GUI smoke test —
window opens titled "chat", model dropdown changes selection, sending a
message (Send button and Enter) shows the reply, bad/empty input does not
crash. Behaviour must be identical before/after phases 2–5; only phase 6
changes behaviour (error display, no lost input, non-blocking send).

## 6. Priority order

1. Tests for pure functions + extract `sanitize`/`retry_after`/`rate_limit` (low risk, immediate testability).
2. `config.rs` + `api.rs` extraction; `lib.rs` (untangles the god struct).
3. README rewrite + `.env.example` + `ARCHITECTURE.MD` (stops docs lying).
4. Refresh `SECURITY_SUMMARY.MD` / triage `CARGO_AUDIT.MD`; decide/document vendored `ggegui`.
5. Later, separately: UI error state, input-loss fix, off-thread networking.

## Files reviewed

- `src/main.rs` (363 lines), `Cargo.toml`, `README.md`
- `SECURITY_SUMMARY.MD`, `CARGO_AUDIT.MD`
- `ggegui/Cargo.toml` (+ `.orig`), `ggegui/src/lib.rs`
