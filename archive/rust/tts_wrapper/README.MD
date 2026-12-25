# tts_wrapper

A small Rust wrapper around the [`tts`](https://crates.io/crates/tts)
crate (0.26.x, MIT) — high-level text-to-speech over each operating
system's own speech service:

- Windows: SAPI / WinRT
- macOS/iOS: AppKit (≤10.13) / AVFoundation (≥10.14)
- Linux: [Speech Dispatcher](https://freebsoft.org/speechd)
- Android: JNI
- WebAssembly

Upstream API reference: <https://docs.rs/tts/latest/tts/>
(verified against `tts` 0.26.3: `Tts::default()`, `speak(text,
interrupt)`, `stop`, `voices`, `set_rate`, `is_speaking`; error type
`tts::Error`).

**This is the preferred text-to-speech library in this repository for
speaking text aloud.** It is listed as such in the root
[`README.MD`](../../README.MD). Spoken instructions in games (e.g. the
kid-friendly Golf in `rust/golf_kids/`) go through this wrapper, so
they use the user's natural OS voices and OS voice settings with no
synthesizer or voice data bundled into the binary.

## Why a wrapper, and how it relates to `speech_synthesis`

The upstream `tts` API is already small, but every caller otherwise
has to handle the same realities itself:

- **No speech service available.** On Linux, `Tts::default()` fails
  when the `speech-dispatcher` daemon is not installed/running (the
  usual case in containers and CI). A game must not crash — it should
  degrade to silence and keep showing text on screen.
- **Tests must not need audio hardware.** Headless tests need to
  assert on the exact text a game tried to speak.
- **One error type.** Callers get a single `TtsWrapperError` instead of
  juggling platform backends.

So this crate exposes one [`Speaker`](src/lib.rs) trait with three
implementations:

| Type | What it does |
|---|---|
| `TtsSpeaker` | The real thing: wraps `tts::Tts::default()`. `say` queues non-interrupting speech, `say_now` interrupts, plus `stop`, `is_speaking`, `voice_names`, `current_voice_name`, `set_voice_by_name`, `set_rate`. |
| `SilentSpeaker` | Makes no sound; records every message (`spoken_messages()`). For tests, CI, and headless runs. |
| `best_effort_speaker()` | Returns a `Box<dyn Speaker>`: a `TtsSpeaker` if an OS speech service is available, else a `SilentSpeaker`. |

The sibling crate [`rust/speech_synthesis/`](../speech_synthesis/README.MD)
is **not** replaced by this one: it renders text to WAV bytes offline
with a pure-Rust eSpeak NG port (no OS speech service needed), which
this wrapper cannot do (the `tts` crate only speaks live). Use
`tts_wrapper` for live spoken output through the OS (the preferred
route — natural voices, accessibility integration), and
`speech_synthesis` when a caller needs actual audio samples/files.

## Usage

```rust
use tts_wrapper::Speaker;

// Spoken through the OS voices:
let mut speaker = tts_wrapper::TtsSpeaker::new()?;
speaker.say("Hello, world")?;        // queued
speaker.say_now("Listen to this")?;  // interrupts current speech
speaker.stop()?;

// Voice selection (names come from `voice_names()`):
let voices = speaker.voice_names()?;
if let Some(first) = voices.first() {
    speaker.set_voice_by_name(first)?;
}
let current = speaker.current_voice_name()?; // Option<String>

// Or speak if possible, stay silent otherwise (games, CI):
let mut speaker = tts_wrapper::best_effort_speaker();
speaker.say("Your turn")?;

// One-shot helper:
tts_wrapper::speak_once("Hello, world")?;
```

Requires the OS speech service at runtime (on Linux: the
`speech-dispatcher` daemon). Building on Linux additionally needs the
Speech Dispatcher client library headers, because the upstream
crate's `speech-dispatcher-sys` build script bindgens against
`libspeechd` — install them with e.g.
`sudo apt install libspeechd-dev` (Ubuntu/Debian). Windows/macOS
builds need no extra packages. Without a running speech service,
`TtsSpeaker::new()` fails and `best_effort_speaker()` falls back to
`SilentSpeaker`, which is what the tests and headless runs use.

## Demo binary

Execute cargo commands from the repository root:

```sh
cargo run --manifest-path rust/tts_wrapper/Cargo.toml --release             # speak an intro
cargo run --manifest-path rust/tts_wrapper/Cargo.toml --release -- hello world
cargo run --manifest-path rust/tts_wrapper/Cargo.toml --release -- --voices # list OS voices
```

## GUI demo

The sibling crate [`gui/`](gui/README.MD) (`tts_wrapper_gui`, egui via
eframe) is the windowed counterpart of the demo binary: pick a voice
from a combo box of the OS voices (`voice_names` /
`set_voice_by_name`), type into a multi-line text box, and press
**Speak** (or Ctrl+Enter) to hear it spoken — with Stop, voice
refresh, and a `--check` mode that lists the voices headlessly. It
needs a display plus eframe's windowing/GL system libraries; see
[gui/README.MD](gui/README.MD) for the package list and details.

```sh
cargo run --manifest-path rust/tts_wrapper/Cargo.toml -p tts_wrapper_gui             # egui window
cargo run --manifest-path rust/tts_wrapper/Cargo.toml -p tts_wrapper_gui -- --check  # list voices once
```

## Testing

```sh
cargo test --manifest-path rust/tts_wrapper/Cargo.toml
```

The tests exercise the `SilentSpeaker` (message recording, empty-text
rejection) and the headless behaviour of `best_effort_speaker()`. They
intentionally do **not** require a running speech service or audio
hardware, so they pass in containers/CI.
