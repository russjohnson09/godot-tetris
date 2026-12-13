# speech_synthesis

A small, sharable Rust library that turns text into speech. Text is
synthesized offline into 22 050 Hz mono 16-bit PCM (or WAV bytes) by the
pure-Rust [`espeak-ng`](https://crates.io/crates/espeak-ng) 0.3 port of
[eSpeak NG](https://github.com/espeak-ng/espeak-ng), with the English
phoneme tables and dictionary embedded in the binary, and can be played
through the default audio output device (via
[rodio](https://crates.io/crates/rodio) 0.23, the same audio backend used
by `rust/soundboard`).

The crate is built as both a shared library (`cdylib` — `.so`/`.dll`/`.dylib`)
and a normal Rust library (`rlib`), so other projects can either depend on it
as a crate or load the shared object.

## Library research

This project started by surveying the existing Rust speech-synthesis options
on crates.io. Candidates were judged by, in priority order: **ease of use**,
**fewer OS-specific dependencies**, and **size** (download/build footprint).
Download counts below are from crates.io as of December 2026.

| Crate | What it is | Ease of use | OS-specific dependencies | Size |
|---|---|---|---|---|
| [`tts`](https://crates.io/crates/tts) 0.26 (515k downloads) | High-level API over each OS's speech service: SAPI/WinRT on Windows, AppKit/AVFoundation on macOS/iOS, Speech Dispatcher on Linux, JNI on Android, WebAssembly. | Best-in-class: `Tts::default()?` then `speak(text, false)?`. Handles playback, rate/pitch/voices, screen-reader detection. | Highest in kind: needs the OS speech service installed *and running* — on Linux that is the `speech-dispatcher` daemon (typically backed by espeak-ng), which does not exist in containers/CI. Voices and behaviour vary with the user's OS configuration. | Crate itself is tiny (~82 KB source), but the actual synthesizer lives outside the binary (provided by the OS). |
| [`espeak-ng`](https://crates.io/crates/espeak-ng) 0.3 (54k downloads) | **Pure-Rust port of eSpeak NG.** Formant synthesis identical in spirit to the C original; 100+ languages available as per-language data crates. | Good: `EspeakNg::with_data_dir(lang, dir)` + `synth(text)` → `(Vec<i16>, 22050)` PCM, plus one-shot `text_to_pcm(lang, text)`. Data files are embedded and extracted to a temp dir by `install_bundled_languages`. | **None.** Pure Rust (`forbid(unsafe_code)` outside an optional test-only FFI feature); core deps are only `bitflags` + `thiserror`, the phoneme-data crate has no dependencies at all. Identical output on Linux/Windows/macOS; no system packages, daemons, or model downloads. | English stack ≈ 1.5 MB of crate downloads (engine 943 KB + phoneme tables 413 KB + English dictionary 115 KB); the compiled library is a few MB. |
| [`espeak-rs`](https://crates.io/crates/espeak-rs) 0.2 (224k downloads) | Safe FFI bindings to the C `libespeak-ng`. Same voices as the port above. | Similar to the port. | Needs system `libespeak-ng-dev` headers + `/usr/share/espeak-ng-data` installed per-OS (apt/brew/etc.) at build and run time. | Small binary, but the system library + data files are an OS-specific install. |
| [`sherpa-onnx`](https://crates.io/crates/sherpa-onnx) 2.0 (1.1M downloads) | Safe wrapper for the sherpa-onnx toolkit (speech recognition *and* neural TTS via ONNX models such as Piper/VITS). | Moderate: load a model + tokens config, then generate samples. TTS is one feature among many in an STT-first toolkit. | Downloads **per-platform prebuilt native binaries** (ONNX Runtime + sherpa-onnx) at build time via `sherpa-onnx-sys`. Voice models are separate files the user must fetch (~60 MB per Piper voice). | Largest of the serious options: tens of MB of runtime inside the build, plus model files outside it. Best (neural) voice quality. |
| [`piper-rs`](https://crates.io/crates/piper-rs) 0.2 (128k downloads) | Runs [Piper](https://github.com/rhasspy/piper) neural TTS models in Rust. | Moderate: needs a model + config JSON per voice. | Needs both a prebuilt ONNX Runtime (`ort`) *and* system `libespeak-ng` (via `espeak-rs`) for phonemization, plus model files. | Heavy: ONNX runtime build/download + model files. High voice quality. |
| [`pocket-tts`](https://crates.io/crates/pocket-tts) 0.6 (116k downloads) | New Candle-based neural TTS (Pocket TTS): pure Rust, CPU inference. | Easy-ish API, but very new (0.6.x). | No native libs, but pulls a large ML dep tree (candle-core/nn/transformers, tokenizers, `hf-hub` — model weights ~100 MB class are downloaded from Hugging Face at runtime). | Very large build tree and runtime footprint; slow compiles. High voice quality. |
| [`flite`](https://crates.io/crates/flite) 0.0.3 (4k downloads), [`fliters`](https://crates.io/crates/fliters) 0.1 (11k) | FFI bindings to Festival Lite (small C TTS library). | Immature 0.0.x APIs, minimal documentation. | Compiled C library (via `flite-sys`); voice data ~1–2 MB. Portable in principle. | Small, but the Rust bindings are pre-1.0 with a tiny user base — high adoption risk. |

Also considered and set aside: `any-tts` (0.2, Candle adapters — newer/smaller
than pocket-tts), `misaki-rs` (a grapheme-to-phoneme engine for Kokoro —
still needs a neural engine underneath), and cloud speech APIs (e.g.
Deepgram — network + API key, not a local synthesis library).

### Decision: pure-Rust `espeak-ng` 0.3

Against the three priorities, in order:

1. **Ease of use.** The `tts` crate has the nicest API, but `espeak-ng` is
   nearly as simple — one call (`synth`) returns ready-to-use PCM, and this
   repo already plays PCM/WAV through rodio (`rust/soundboard`), so
   synthesizing WAV bytes and playing them via `play_wav` is a drop-in
   pattern here. The one extra step (extracting embedded data files to a
   temp dir) is handled inside this crate (`bundled_data_dir` in `lib.rs`),
   not by callers.
2. **Fewer OS-specific dependencies.** The pure-Rust port wins outright: no
   system libraries, no running services, no per-platform binaries, no
   package-manager prerequisites — it builds and behaves identically on
   Linux, Windows, and macOS. Every other candidate needs at least one of:
   an OS speech service (`tts` — Speech Dispatcher on Linux, absent in
   containers/CI), OS-installed system libraries (`espeak-rs`, `piper-rs`),
   per-platform prebuilt binaries (`sherpa-onnx`), or runtime model
   downloads (`pocket-tts`).
3. **Size.** The English configuration is ~1.5 MB of crate downloads total
   and a few MB compiled. `tts`'s crate is smaller still, but that excludes
   the OS-provided synthesizer it cannot work without; counted honestly,
   the pure-Rust eSpeak NG stack is the smallest *self-contained* option.
   The neural options are 10–100× larger once runtimes and voices are
   counted.

A practical bonus: synthesis works **headless**, so `cargo test` can assert
on real synthesized audio (non-silent PCM, valid WAV, rodio-decodable)
without audio hardware or daemons — the same testing pattern `soundboard`
uses. With `tts` on Linux the equivalent test cannot even start the engine
without a running `speech-dispatcher`.

**Trade-offs to know about:**
- *Voice quality.* eSpeak NG voices are intelligible but robotic. If
  natural-sounding speech ever becomes a requirement, `sherpa-onnx` + a
  Piper voice (or `pocket-tts`) is the upgrade path; `SpeechSynthesizer`'s
  API (text in → PCM/WAV out) is designed so the engine can be swapped
  underneath without changing callers.
- *OS-native voices/accessibility.* If OS voices or screen-reader
  integration are ever needed, `tts` is the natural swap-in. Not needed
  today.
- *Maturity.* `tts` (515k) and `sherpa-onnx` (1.1M) have larger user bases
  than the espeak-ng port (54k). The port ships an extensive test suite
  (including parity tests against the C library) and forbids unsafe code;
  the dependency/size wins were judged worth the smaller community.

## Usage

```rust
use speech_synthesis::{SpeechSynthesizer, Speaker};

// Synthesize without any audio hardware:
let synth = SpeechSynthesizer::new()?;            // default (English) voice
let pcm: (Vec<i16>, u32) = synth.synthesize_pcm("Hello, world")?;
let wav: Vec<u8> = synth.synthesize_wav("Hello, world")?;
std::fs::write("hello.wav", wav)?;

// Or speak through the default audio device:
let speaker = Speaker::new()?;
speaker.say("Hello, world")?;                     // queued asynchronously

// One-shot helpers (no synthesizer to keep around):
let wav = speech_synthesis::synthesize_wav("Hello, world")?;
```

On this crate's own errors are reported as `speech_synthesis::SpeechError`
(`Data` when the embedded data cannot be prepared, `Synthesis` when the
engine fails, `NoAudioDevice` when no output device is available, `Decode`
when WAV bytes cannot be decoded).

### Adding languages

Only English data is embedded by default (the `bundled-data-en` feature of
`espeak-ng`, chosen to keep the binary small). To add a language, enable its
feature — e.g. `bundled-data-de` for German — and construct the synthesizer
with `SpeechSynthesizer::with_language("de")`. The library extracts whatever
languages were compiled in (via `espeak_ng::bundled_languages()`) to a temp
directory automatically.

## Demo binary

Execute all cargo commands from the repository root:

```sh
cargo run --manifest-path rust/speech_synthesis/Cargo.toml --release                     # speak the intro through the default device
cargo run --manifest-path rust/speech_synthesis/Cargo.toml --release -- hello world      # speak "hello world"
cargo run --manifest-path rust/speech_synthesis/Cargo.toml --release -- hello.wav        # write the intro to hello.wav instead
cargo run --manifest-path rust/speech_synthesis/Cargo.toml --release -- hello world hello.wav # write "hello world" to hello.wav
```

## Testing

```sh
cargo test --manifest-path rust/speech_synthesis/Cargo.toml
```

The tests synthesize "Hello world" with the embedded English voice and
verify the PCM is non-silent at 22 050 Hz, the WAV header/chunk sizes are
correct, rodio can decode the generated WAV, and empty text yields a
header-only WAV — none of which require audio hardware.
