//! `a4_virtual_mic` — a virtual microphone fed with a constant A4 note.
//!
//! This crate does the opposite of the sibling `microphone` library: instead
//! of *reading* a microphone, it *is* one. It generates a continuous 440 Hz
//! sine wave (A4) and feeds it into a virtual microphone input device, so
//! any application that records audio can be pointed at the virtual mic and
//! will hear a constant A4 tone.
//!
//! # How the virtual microphone works (Ubuntu / Linux)
//!
//! A user-mode program cannot invent a hardware microphone, but it can ask
//! the desktop sound server (PulseAudio, or PipeWire's PulseAudio-compatible
//! server `pipewire-pulse`, the default on modern Ubuntu) for a virtual
//! device. This crate uses the standard recipe (see `man pulseaudio-modules`):
//!
//! 1. `module-null-sink` creates a silent sink named e.g. `a4_virtual_mic_sink`.
//!    Anything played into that sink is normally discarded.
//! 2. `module-remap-source` exposes that sink's *monitor* output
//!    (`a4_virtual_mic_sink.monitor`) as a new *source* named `a4_virtual_mic`
//!    ("A4 Virtual Microphone") — a microphone other applications can record
//!    from. Whatever is played into the sink appears on the source.
//! 3. This crate streams the generated A4 samples into the sink with
//!    `paplay --device=a4_virtual_mic_sink`, so the source delivers constant A4.
//!
//! # Listening in on a real microphone (passthrough)
//!
//! Instead of (or as an alternative to) the generated tone, the virtual
//! microphone can *listen in on a different microphone and use its
//! output*: [`MicPassthrough`] loads `module-loopback` with
//! `source=<that microphone>` and `sink=a4_virtual_mic_sink`, so the
//! sound server itself copies the real microphone's audio into the
//! virtual sink and apps recording the virtual source hear the real mic
//! (with its latency handled by the server). No extra capture process or
//! sample-format conversion is involved, and the tools needed are the
//! same `pactl` the virtual device already requires. The source defaults
//! to the server's default source (`pactl info`) and can be overridden
//! with an explicit `pactl list sources` name. A source that *is* the
//! virtual microphone (or its sink/monitor) is rejected, so the relay
//! can never feed the virtual mic's own output back into itself.
//!
//! Both `pactl` (load/unload modules) and `paplay` (play samples) come from
//! the `pulseaudio-utils` package on Ubuntu; they work against a
//! `pipewire-pulse` server too. Building needs the same `libasound2-dev`
//! as the `microphone` library for the cpal speaker fallback.
//!
//! # Fallbacks
//!
//! - **Speakers** — [`A4Speaker`] plays the tone to the default output device
//!   via cpal (all platforms). A real microphone nearby will pick it up
//!   acoustically; on Windows this is the only option, because a true virtual
//!   microphone there requires a signed virtual-audio-cable kernel driver,
//!   which a user-mode Rust crate cannot provide.
//! - **WAV export** — [`a4_wav_bytes`] renders the tone to an in-memory WAV
//!   file that can be played into the virtual sink with any player, e.g.
//!   `paplay --device=a4_virtual_mic_sink a4.wav`, on any platform.
//!
//! # Example
//!
//! ```no_run
//! use a4_virtual_mic::{VirtualMicConfig, VirtualMicrophone};
//!
//! let config = VirtualMicConfig::default();
//! let mic = VirtualMicrophone::create(&config)?;
//! println!("virtual mic '{}' is ready (sink {}, source {})",
//!     config.description, mic.sink_module_id(), mic.source_module_id());
//! // Stream A4 into it with `A4PaplayPlayer::to_sink` (see the demo binary),
//! // then unload the modules again:
//! mic.stop()?;
//! # Ok::<(), a4_virtual_mic::VirtualMicError>(())
//! ```
//!
//! Errors are reported as [`VirtualMicError`]; on a machine without
//! `pactl`/`paplay` or a running sound server those are clean errors,
//! never panics. The tone generator itself is pure and testable without
//! any audio hardware.

use std::fmt;
use std::io::{self, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Frequency of the musical note A4 in Hertz (concert pitch).
pub const A4_FREQUENCY_HZ: f32 = 440.0;
/// Default sample rate in Hz for generated/streamed audio.
pub const DEFAULT_SAMPLE_RATE: u32 = 48_000;
/// Default peak amplitude of the generated tone, normalized `f32`
/// (`1.0` is full scale). `0.5` leaves headroom and reads clearly as
/// sound (RMS ≈ 0.35) to level detectors such as the `microphone` crate's.
pub const DEFAULT_AMPLITUDE: f32 = 0.5;
/// Default name of the virtual sink the tone is played into. Deliberately
/// different from [`VIRTUAL_SOURCE_NAME`]: PulseAudio/PipeWire keep sink
/// and source names in one namespace, so giving both devices the same
/// name makes the server rename the source to `<name>.2`.
pub const VIRTUAL_SINK_NAME: &str = "a4_virtual_mic_sink";
/// Default name of the virtual microphone (source) other apps record from.
pub const VIRTUAL_SOURCE_NAME: &str = "a4_virtual_mic";
/// Human-readable description shown for the virtual microphone in sound
/// settings and app device pickers.
pub const VIRTUAL_MIC_DESCRIPTION: &str = "A4 Virtual Microphone";
/// Default `module-loopback` latency (ms) for [`MicPassthrough`]: low
/// enough to feel live, high enough that the server is not starved of
/// buffers when the two devices' clocks drift apart.
pub const DEFAULT_LOOPBACK_LATENCY_MSEC: u32 = 50;

/// Errors that can occur while creating the virtual microphone, streaming
/// the tone, or playing it through the speakers.
#[derive(Debug)]
pub enum VirtualMicError {
    /// This operation needs the `pactl`/`paplay` sound-server tools, which
    /// only exist on Unix sound-server systems (PulseAudio/PipeWire).
    UnsupportedPlatform,
    /// The `pactl` executable could not be started (not installed).
    PactlNotFound(io::Error),
    /// The `paplay` executable could not be started (not installed).
    PaplayNotFound(io::Error),
    /// A `pactl`/`paplay` command ran but failed.
    CommandFailed {
        /// Program that was run (`pactl` or `paplay`).
        program: String,
        /// Arguments it was run with.
        args: Vec<String>,
        /// Exit status of the program.
        status: String,
        /// Everything the program wrote to stderr.
        stderr: String,
    },
    /// No audio output device (for the speaker fallback) is available.
    NoOutputDevice,
    /// A passthrough source was requested but none could be chosen: no
    /// explicit source was given and the server reports no default source.
    NoMicrophoneSource,
    /// The requested passthrough source is empty or is the virtual
    /// microphone itself (feeding it back would loop its own output).
    InvalidPassthroughSource(String),
    /// Getting the output device configuration failed.
    DeviceConfig(cpal::Error),
    /// Building the speaker playback stream failed.
    StreamBuild(cpal::Error),
    /// Starting the speaker playback stream failed.
    StreamPlay(cpal::Error),
    /// The output device sample format is not one this crate converts.
    UnsupportedSampleFormat(String),
    /// Any other I/O failure (e.g. broken pipe while streaming).
    Io(io::Error),
}

impl fmt::Display for VirtualMicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VirtualMicError::UnsupportedPlatform => write!(
                f,
                "virtual microphone devices need a PulseAudio/PipeWire sound \
                 server (Ubuntu/Linux); on this platform use the speaker \
                 fallback or export a WAV file instead"
            ),
            VirtualMicError::PactlNotFound(e) => write!(
                f,
                "could not run `pactl` ({e}); install it with \
                 `sudo apt install pulseaudio-utils`"
            ),
            VirtualMicError::PaplayNotFound(e) => write!(
                f,
                "could not run `paplay` ({e}); install it with \
                 `sudo apt install pulseaudio-utils`"
            ),
            VirtualMicError::CommandFailed {
                program,
                args,
                status,
                stderr,
            } => {
                let detail = stderr.trim();
                if detail.is_empty() {
                    write!(f, "`{program} {}` failed ({status})", args.join(" "))
                } else {
                    write!(
                        f,
                        "`{program} {}` failed ({status}): {detail}",
                        args.join(" ")
                    )
                }
            }
            VirtualMicError::NoOutputDevice => write!(f, "no audio output device found"),
            VirtualMicError::NoMicrophoneSource => write!(
                f,
                "no microphone source to listen in on: no source was named and \
                 the sound server reports no default source"
            ),
            VirtualMicError::InvalidPassthroughSource(source) => write!(
                f,
                "invalid passthrough microphone source '{source}': name a real \
                 microphone source from `pactl list sources short`, not the \
                 virtual microphone itself"
            ),
            VirtualMicError::DeviceConfig(e) => {
                write!(f, "could not get output device configuration: {e}")
            }
            VirtualMicError::StreamBuild(e) => {
                write!(f, "could not open speaker playback stream: {e}")
            }
            VirtualMicError::StreamPlay(e) => {
                write!(f, "could not start speaker playback stream: {e}")
            }
            VirtualMicError::UnsupportedSampleFormat(format) => {
                write!(f, "unsupported output sample format: {format}")
            }
            VirtualMicError::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl std::error::Error for VirtualMicError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            VirtualMicError::PactlNotFound(e) | VirtualMicError::PaplayNotFound(e) => Some(e),
            VirtualMicError::DeviceConfig(e)
            | VirtualMicError::StreamBuild(e)
            | VirtualMicError::StreamPlay(e) => Some(e),
            VirtualMicError::Io(e) => Some(e),
            VirtualMicError::UnsupportedPlatform
            | VirtualMicError::CommandFailed { .. }
            | VirtualMicError::NoOutputDevice
            | VirtualMicError::NoMicrophoneSource
            | VirtualMicError::InvalidPassthroughSource(_)
            | VirtualMicError::UnsupportedSampleFormat(_) => None,
        }
    }
}

impl From<io::Error> for VirtualMicError {
    fn from(error: io::Error) -> Self {
        VirtualMicError::Io(error)
    }
}

/// Clamps an amplitude to `0.0..=1.0`, falling back to
/// [`DEFAULT_AMPLITUDE`] for a non-finite value.
fn clamp_amplitude(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        DEFAULT_AMPLITUDE
    }
}

/// A continuous sine-tone generator with phase carried across buffers.
///
/// Feed it with [`fill`](ToneGenerator::fill) (mono) or
/// [`fill_interleaved`](ToneGenerator::fill_interleaved) (multi-channel)
/// to get the next chunk of samples; the phase advances sample by sample
/// and wraps, so chunk after chunk forms one unbroken sine wave with no
/// clicks or restarts. This is the pure, hardware-free core of the crate:
///
/// ```rust
/// use a4_virtual_mic::ToneGenerator;
/// let mut tone = ToneGenerator::a4(48_000, 0.5);
/// let mut chunk = [0.0f32; 480];
/// tone.fill(&mut chunk); // 10 ms of A4 at 48 kHz
/// assert!(chunk.iter().any(|s| s.abs() > 0.4));
/// ```
#[derive(Clone, Debug)]
pub struct ToneGenerator {
    frequency_hz: f32,
    sample_rate: u32,
    amplitude: f32,
    /// Phase within the current cycle, kept in `0.0..1.0` so precision
    /// does not degrade over long streams.
    phase_cycles: f32,
}

impl ToneGenerator {
    /// Creates a generator for `frequency_hz` at `sample_rate` Hz with peak
    /// `amplitude` (normalized `f32`, `1.0` = full scale).
    ///
    /// Invalid input is sanitized rather than failing: a zero sample rate
    /// becomes [`DEFAULT_SAMPLE_RATE`], a non-positive/non-finite frequency
    /// becomes A4 ([`A4_FREQUENCY_HZ`]), and the amplitude is clamped to
    /// `0.0..=1.0` ([`DEFAULT_AMPLITUDE`] if non-finite).
    pub fn new(frequency_hz: f32, sample_rate: u32, amplitude: f32) -> Self {
        let frequency_hz = if frequency_hz.is_finite() && frequency_hz > 0.0 {
            frequency_hz
        } else {
            A4_FREQUENCY_HZ
        };
        ToneGenerator {
            frequency_hz,
            sample_rate: if sample_rate == 0 {
                DEFAULT_SAMPLE_RATE
            } else {
                sample_rate
            },
            amplitude: clamp_amplitude(amplitude),
            phase_cycles: 0.0,
        }
    }

    /// Creates a generator for the constant A4 note (440 Hz).
    pub fn a4(sample_rate: u32, amplitude: f32) -> Self {
        ToneGenerator::new(A4_FREQUENCY_HZ, sample_rate, amplitude)
    }

    /// The tone frequency in Hertz.
    pub fn frequency_hz(&self) -> f32 {
        self.frequency_hz
    }

    /// The sample rate the generated samples assume, in Hertz.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// The (sanitized) peak amplitude of the generated tone.
    pub fn amplitude(&self) -> f32 {
        self.amplitude
    }

    /// The next single sample, advancing the phase by one sample period.
    pub fn next_sample(&mut self) -> f32 {
        let sample = self.amplitude * (2.0 * std::f32::consts::PI * self.phase_cycles).sin();
        self.phase_cycles += self.frequency_hz / self.sample_rate as f32;
        self.phase_cycles -= self.phase_cycles.floor();
        sample
    }

    /// Fills `out` with the next chunk of mono samples, continuing the
    /// phase where the previous chunk left off.
    pub fn fill(&mut self, out: &mut [f32]) {
        for sample in out.iter_mut() {
            *sample = self.next_sample();
        }
    }

    /// Fills interleaved multi-channel `out` (frame = one sample per
    /// channel); every channel receives the same tone sample. A channel
    /// count of `0` is treated as mono.
    pub fn fill_interleaved(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let sample = self.next_sample();
            for channel_sample in frame.iter_mut() {
                *channel_sample = sample;
            }
        }
    }
}

/// Generates `num_samples` mono samples of a sine tone at `frequency_hz`,
/// starting at phase zero. Equivalent to filling a buffer from a fresh
/// [`ToneGenerator`].
pub fn generate_tone(
    frequency_hz: f32,
    sample_rate: u32,
    amplitude: f32,
    num_samples: usize,
) -> Vec<f32> {
    let mut generator = ToneGenerator::new(frequency_hz, sample_rate, amplitude);
    let mut samples = vec![0.0; num_samples];
    generator.fill(&mut samples);
    samples
}

/// Generates `num_samples` mono samples of the constant A4 note (440 Hz),
/// starting at phase zero.
pub fn generate_a4(sample_rate: u32, amplitude: f32, num_samples: usize) -> Vec<f32> {
    generate_tone(A4_FREQUENCY_HZ, sample_rate, amplitude, num_samples)
}

/// Estimates the frequency of a sine-like buffer by counting positive
/// zero crossings: `crossings * sample_rate / num_samples`.
///
/// Approximate by nature (accurate to a few Hertz for a clean tone of a
/// fraction of a second or longer); silence, an empty buffer, or a zero
/// sample rate estimate as `0.0`. Useful for checking generated audio —
/// and audio captured back from the virtual microphone — really is A4.
pub fn estimate_frequency(samples: &[f32], sample_rate: u32) -> f32 {
    if sample_rate == 0 || samples.len() < 2 {
        return 0.0;
    }
    let crossings = samples
        .windows(2)
        .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
        .count();
    crossings as f32 * sample_rate as f32 / samples.len() as f32
}

/// Renders `seconds` of the constant A4 note as 16-bit PCM mono WAV bytes
/// (44-byte RIFF header), like `soundboard::synthesize_melody`.
///
/// A zero sample rate becomes [`DEFAULT_SAMPLE_RATE`]; a non-positive or
/// non-finite `seconds` yields a header-only WAV with no samples. The
/// result can be played into the virtual sink with any player, e.g.
/// `paplay --device=a4_virtual_mic_sink a4.wav`.
pub fn a4_wav_bytes(sample_rate: u32, amplitude: f32, seconds: f32) -> Vec<u8> {
    let sample_rate = if sample_rate == 0 {
        DEFAULT_SAMPLE_RATE
    } else {
        sample_rate
    };
    let num_samples = if seconds.is_finite() && seconds > 0.0 {
        (seconds * sample_rate as f32).round() as usize
    } else {
        0
    };
    let amplitude = clamp_amplitude(amplitude);
    let samples = generate_a4(sample_rate, amplitude, num_samples);

    let data_size = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_size as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_size).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // audio format: PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // channels: mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    for sample in samples {
        let value = (sample * i16::MAX as f32)
            .round()
            .clamp(i16::MIN as f32, i16::MAX as f32);
        wav.extend_from_slice(&(value as i16).to_le_bytes());
    }
    wav
}

/// Encodes mono `f32` samples as little-endian bytes, the raw format
/// fed to `paplay --format=float32le`.
fn encode_f32le(samples: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(samples.len() * 4);
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

/// Names and description of the virtual microphone devices to create.
///
/// The defaults ([`VIRTUAL_SINK_NAME`], [`VIRTUAL_SOURCE_NAME`],
/// [`VIRTUAL_MIC_DESCRIPTION`]) make a source called "A4 Virtual
/// Microphone" appear in the sound server's source list, ready to be
/// selected as the microphone in any recording application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualMicConfig {
    /// Name of the null sink the tone is played into (also the prefix of
    /// its monitor source, `<sink_name>.monitor`).
    pub sink_name: String,
    /// Name of the virtual microphone (source) other apps record from.
    pub source_name: String,
    /// Human-readable device description.
    pub description: String,
}

impl Default for VirtualMicConfig {
    fn default() -> Self {
        VirtualMicConfig {
            sink_name: VIRTUAL_SINK_NAME.to_string(),
            source_name: VIRTUAL_SOURCE_NAME.to_string(),
            description: VIRTUAL_MIC_DESCRIPTION.to_string(),
        }
    }
}

impl VirtualMicConfig {
    /// Name of the sink's monitor source, which the remap module exposes
    /// as the virtual microphone: `<sink_name>.monitor`.
    pub fn monitor_source_name(&self) -> String {
        format!("{}.monitor", self.sink_name)
    }

    /// `pactl` arguments loading the null sink (`module-null-sink`).
    pub fn null_sink_args(&self) -> Vec<String> {
        vec![
            "load-module".to_string(),
            "module-null-sink".to_string(),
            format!("sink_name={}", self.sink_name),
            format!(
                "sink_properties=device.description={}",
                pactl_safe_description(&self.description)
            ),
        ]
    }

    /// `pactl` arguments loading the remap source (`module-remap-source`)
    /// that publishes the sink monitor as the virtual microphone.
    pub fn remap_source_args(&self) -> Vec<String> {
        vec![
            "load-module".to_string(),
            "module-remap-source".to_string(),
            format!("master={}", self.monitor_source_name()),
            format!("source_name={}", self.source_name),
            format!(
                "source_properties=device.description={}",
                pactl_safe_description(&self.description)
            ),
        ]
    }
}

/// Makes a device description safe to embed in a `pactl load-module`
/// argument: whitespace, commas, and quotes become `_`.
///
/// `pactl` serializes module arguments as one space-separated string for
/// the server, and the server splits property lists on commas/spaces —
/// a description like `A4 Virtual Microphone` (with spaces) makes
/// `module-null-sink` fail with "Module initialization failed" (verified
/// against PulseAudio 17; quoting does not survive the round trip). The
/// human-readable [`VirtualMicConfig::description`] is kept for display
/// in this crate's output; the device shows the sanitized form in sound
/// settings.
fn pactl_safe_description(description: &str) -> String {
    description
        .chars()
        .map(|c| {
            if c.is_whitespace() || c == ',' || c == '"' {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// Parses the module index printed by a successful
/// `pactl load-module ...` (just the number, on its own line).
pub fn parse_module_id(output: &str) -> Option<u32> {
    output.trim().lines().next()?.trim().parse().ok()
}

/// Splits one `pactl list ... short` line into fields. The columns are
/// tab-separated; fall back to whitespace when no tabs are present.
fn short_line_fields(line: &str) -> Vec<&str> {
    if line.contains('\t') {
        line.split('\t').collect()
    } else {
        line.split_whitespace().collect()
    }
}

/// Finds the module indices of this crate's virtual-mic modules in
/// `pactl list modules short` output, returned loopback module(s) first
/// ([`MicPassthrough`] relays into our sink), then the source module (it
/// depends on the sink, so it must be unloaded first), then the sink
/// module. Matches on the `module-remap-source` /
/// `module-null-sink` arguments carrying our configured names, and on
/// `module-loopback` arguments carrying our sink name.
pub fn virtual_mic_module_ids(modules_short_output: &str, config: &VirtualMicConfig) -> Vec<u32> {
    let sink_arg = format!("sink_name={}", config.sink_name);
    let source_arg = format!("source_name={}", config.source_name);
    let loopback_arg = format!("sink={}", config.sink_name);
    let mut loopback_ids = Vec::new();
    let mut sink_ids = Vec::new();
    let mut source_ids = Vec::new();
    for line in modules_short_output.lines() {
        let fields = short_line_fields(line);
        let (Some(id_text), Some(module)) = (fields.first(), fields.get(1)) else {
            continue;
        };
        let Ok(id) = id_text.parse::<u32>() else {
            continue;
        };
        let arguments = if fields.len() > 2 {
            fields[2..].join(" ")
        } else {
            String::new()
        };
        match *module {
            "module-remap-source" if arguments.contains(&source_arg) => source_ids.push(id),
            "module-null-sink" if arguments.contains(&sink_arg) => sink_ids.push(id),
            "module-loopback" if arguments.contains(&loopback_arg) => loopback_ids.push(id),
            _ => {}
        }
    }
    // Loopbacks first: they feed the sink, so they must go before the
    // sink (and its remap source) they depend on are unloaded.
    loopback_ids.extend(source_ids);
    loopback_ids.extend(sink_ids);
    loopback_ids
}

/// Whether `pactl list sources short` output contains a source named
/// exactly `source_name` (the unit's name is the second column).
pub fn list_contains_source(sources_short_output: &str, source_name: &str) -> bool {
    sources_short_output.lines().any(|line| {
        let fields = short_line_fields(line);
        fields.get(1) == Some(&source_name)
    })
}

/// The source names in `pactl list sources short` output, in listing
/// order (the unit's name is the second column). Monitor sources
/// (`<sink>.monitor`) are included: they are real sources a caller may
/// legitimately relay, and choosing one is the caller's decision.
pub fn parse_source_names(sources_short_output: &str) -> Vec<String> {
    sources_short_output
        .lines()
        .filter_map(|line| {
            short_line_fields(line)
                .get(1)
                .map(|name| (*name).to_string())
        })
        .collect()
}

/// Parses the `Default Source: <name>` line of `pactl info` output.
pub fn parse_default_source(pactl_info_output: &str) -> Option<String> {
    let name = pactl_info_output
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case("Default Source"))?
        .1
        .trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

/// Whether `name` is one of `config`'s own devices (the virtual source,
/// its sink, or the sink's monitor) — a passthrough must never listen
/// in on the virtual microphone itself.
fn is_own_device(name: &str, config: &VirtualMicConfig) -> bool {
    name == config.source_name || name == config.sink_name || name == config.monitor_source_name()
}

/// Chooses the microphone a [`MicPassthrough`] will listen in on: the
/// explicitly requested `source` when given (trimmed, non-empty),
/// otherwise the sound server's `default_source`. An empty choice is
/// [`VirtualMicError::NoMicrophoneSource`]; a choice that is the
/// virtual microphone itself is
/// [`VirtualMicError::InvalidPassthroughSource`] (it would feed the
/// virtual mic's output straight back into itself).
pub fn resolve_passthrough_source(
    requested: Option<&str>,
    config: &VirtualMicConfig,
    default_source: Option<&str>,
) -> Result<String, VirtualMicError> {
    let candidate = requested
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .or_else(|| {
            default_source
                .map(str::trim)
                .filter(|name| !name.is_empty())
        });
    let candidate = candidate.ok_or(VirtualMicError::NoMicrophoneSource)?;
    if is_own_device(candidate, config) {
        return Err(VirtualMicError::InvalidPassthroughSource(
            candidate.to_string(),
        ));
    }
    Ok(candidate.to_string())
}

/// `pactl` arguments loading a `module-loopback` that copies the
/// microphone `source_name` into `sink_name` (the virtual mic's sink),
/// so the virtual source publishes that microphone's audio. A latency
/// of `0` falls back to [`DEFAULT_LOOPBACK_LATENCY_MSEC`].
pub fn loopback_module_args(source_name: &str, sink_name: &str, latency_msec: u32) -> Vec<String> {
    let latency_msec = if latency_msec == 0 {
        DEFAULT_LOOPBACK_LATENCY_MSEC
    } else {
        latency_msec
    };
    vec![
        "load-module".to_string(),
        "module-loopback".to_string(),
        format!("source={source_name}"),
        format!("sink={sink_name}"),
        format!("latency_msec={latency_msec}"),
    ]
}

/// Reads a module index from `pactl load-module` stdout, or reports the
/// load as [`VirtualMicError::CommandFailed`] with `args` named.
fn parse_module_id_or_err(output: &str, args: &[String]) -> Result<u32, VirtualMicError> {
    parse_module_id(output).ok_or_else(|| VirtualMicError::CommandFailed {
        program: "pactl".to_string(),
        args: args.to_vec(),
        status: "no module index in output".to_string(),
        stderr: output.trim().to_string(),
    })
}

/// Runs `pactl` with `args` and returns its stdout on success.
#[cfg(unix)]
fn run_pactl(args: &[String]) -> Result<String, VirtualMicError> {
    let output = Command::new("pactl")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                VirtualMicError::PactlNotFound(e)
            } else {
                VirtualMicError::Io(e)
            }
        })?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(VirtualMicError::CommandFailed {
            program: "pactl".to_string(),
            args: args.to_vec(),
            status: output.status.to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// `pactl` argument form exists only where a PulseAudio/PipeWire server
/// does (Unix); elsewhere report the platform limitation cleanly.
#[cfg(not(unix))]
fn run_pactl(_args: &[String]) -> Result<String, VirtualMicError> {
    Err(VirtualMicError::UnsupportedPlatform)
}

/// Whether the `pactl` executable is present and runs.
pub fn pactl_available() -> bool {
    run_pactl(&["--version".to_string()]).is_ok()
}

/// Whether a sound server answers `pactl info` (PulseAudio or
/// `pipewire-pulse` both implement it).
pub fn server_reachable() -> bool {
    run_pactl(&["info".to_string()]).is_ok()
}

/// Whether the virtual microphone `source_name` is currently present in
/// the sound server's source list.
pub fn virtual_source_present(source_name: &str) -> bool {
    match run_pactl(&[
        "list".to_string(),
        "sources".to_string(),
        "short".to_string(),
    ]) {
        Ok(output) => list_contains_source(&output, source_name),
        Err(_) => false,
    }
}

/// The sound server's default source name (from `pactl info`) — the
/// microphone [`MicPassthrough::start_from_default`] listens in on when
/// no source is named explicitly.
///
/// # Errors
///
/// [`VirtualMicError::NoMicrophoneSource`] when the server reports no
/// default source; the usual `pactl` errors otherwise.
pub fn default_source() -> Result<String, VirtualMicError> {
    let info = run_pactl(&["info".to_string()])?;
    parse_default_source(&info).ok_or(VirtualMicError::NoMicrophoneSource)
}

/// Every source name the sound server currently lists
/// (`pactl list sources short`), in listing order — including monitor
/// sources and, while it is loaded, the virtual microphone itself.
/// Use it to offer a caller a choice of microphones to listen in on.
pub fn list_source_names() -> Result<Vec<String>, VirtualMicError> {
    let listing = run_pactl(&[
        "list".to_string(),
        "sources".to_string(),
        "short".to_string(),
    ])?;
    Ok(parse_source_names(&listing))
}

/// Unloads one module by index (`pactl unload-module <id>`).
fn unload_module(id: u32) -> Result<(), VirtualMicError> {
    run_pactl(&["unload-module".to_string(), id.to_string()])?;
    Ok(())
}

/// Unloads any virtual-mic modules for `config` that are currently loaded
/// (found via `pactl list modules short`), loopback relays first, then
/// source module before sink module, and returns the unloaded module
/// indices. This is the cleanup
/// path for a run that was killed before it could call
/// [`VirtualMicrophone::stop`]. Succeeds with an empty list when no such
/// modules are loaded.
pub fn unload_virtual_mic_modules(config: &VirtualMicConfig) -> Result<Vec<u32>, VirtualMicError> {
    let listing = run_pactl(&[
        "list".to_string(),
        "modules".to_string(),
        "short".to_string(),
    ])?;
    let ids = virtual_mic_module_ids(&listing, config);
    let mut first_error: Option<VirtualMicError> = None;
    for id in &ids {
        if let Err(error) = unload_module(*id) {
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(ids),
    }
}

/// A created virtual microphone: the null sink + virtual source pair,
/// loaded into the sound server via `pactl`.
///
/// Creating it does not start any audio; stream the tone into the sink
/// with [`A4PaplayPlayer`], listen in on a real microphone with
/// [`MicPassthrough`], or play anything else to that sink. Call
/// [`stop`](VirtualMicrophone::stop) to unload both modules — e.g.
/// on shutdown. If the process is killed first, the modules stay loaded
/// until [`unload_virtual_mic_modules`] (or the demo binary's `--stop`)
/// removes them.
pub struct VirtualMicrophone {
    config: VirtualMicConfig,
    sink_module_id: u32,
    source_module_id: u32,
}

impl VirtualMicrophone {
    /// Creates the virtual sink and source for `config`
    /// (`module-null-sink` + `module-remap-source`, see the crate docs).
    /// If loading the source fails, the sink module is unloaded again so
    /// no half-created pair is left behind.
    ///
    /// # Errors
    ///
    /// [`VirtualMicError::UnsupportedPlatform`] off Unix,
    /// [`VirtualMicError::PactlNotFound`] when `pactl` is not installed,
    /// and [`VirtualMicError::CommandFailed`] when the sound server is
    /// unreachable or rejects a module.
    pub fn create(config: &VirtualMicConfig) -> Result<Self, VirtualMicError> {
        let sink_args = config.null_sink_args();
        let sink_output = run_pactl(&sink_args)?;
        let sink_module_id = parse_module_id_or_err(&sink_output, &sink_args)?;
        let source_args = config.remap_source_args();
        let source_module_id = match run_pactl(&source_args) {
            Ok(output) => match parse_module_id_or_err(&output, &source_args) {
                Ok(id) => id,
                Err(error) => {
                    let _ = unload_module(sink_module_id);
                    return Err(error);
                }
            },
            Err(error) => {
                let _ = unload_module(sink_module_id);
                return Err(error);
            }
        };
        Ok(VirtualMicrophone {
            config: config.clone(),
            sink_module_id,
            source_module_id,
        })
    }

    /// The configuration this virtual microphone was created with.
    pub fn config(&self) -> &VirtualMicConfig {
        &self.config
    }

    /// Module index of the null sink.
    pub fn sink_module_id(&self) -> u32 {
        self.sink_module_id
    }

    /// Module index of the virtual (remap) source.
    pub fn source_module_id(&self) -> u32 {
        self.source_module_id
    }

    /// Unloads the source module, then the sink module, removing the
    /// virtual microphone from the sound server. Both unloads are
    /// attempted even if the first one fails; the first error (if any)
    /// is returned.
    pub fn stop(&self) -> Result<(), VirtualMicError> {
        let mut first_error: Option<VirtualMicError> = None;
        for id in [self.source_module_id, self.sink_module_id] {
            if let Err(error) = unload_module(id) {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

/// A `module-loopback` relay listening in on a real microphone: the
/// sound server copies that microphone's audio into the virtual mic's
/// sink, so applications recording the virtual source hear the real
/// microphone instead of the generated A4 tone.
///
/// The relay is server-side (see the crate docs), so there is no
/// capture/playback process to manage here — starting it loads one
/// module, [`stop`](MicPassthrough::stop) unloads it. Stop the relay
/// before unloading the virtual microphone it feeds into. If the
/// process is killed first, the loopback stays loaded until
/// [`unload_virtual_mic_modules`] (or the demo binary's `--stop`)
/// removes it by sink name.
///
/// ```no_run
/// use a4_virtual_mic::{MicPassthrough, VirtualMicConfig, VirtualMicrophone};
/// let config = VirtualMicConfig::default();
/// let mic = VirtualMicrophone::create(&config)?;
/// // Relay the default microphone (or name one from `pactl list sources short`):
/// let relay = MicPassthrough::start_from_default(&config, None)?;
/// println!("virtual mic now carries {:?}", relay.source_name());
/// relay.stop()?;
/// mic.stop()?;
/// # Ok::<(), a4_virtual_mic::VirtualMicError>(())
/// ```
pub struct MicPassthrough {
    module_id: u32,
    source_name: String,
    sink_name: String,
    latency_msec: u32,
}

impl MicPassthrough {
    /// Starts listening in on the microphone `source_name` (a
    /// `pactl list sources short` name, also called a *source*),
    /// copying its output into `sink_name` — normally the virtual
    /// mic's sink ([`VirtualMicConfig::sink_name`]), which must already
    /// exist. `latency_msec = 0` uses
    /// [`DEFAULT_LOOPBACK_LATENCY_MSEC`].
    ///
    /// # Errors
    ///
    /// [`VirtualMicError::InvalidPassthroughSource`] for an empty
    /// source or one that is the sink itself / its monitor (feeding
    /// the virtual mic back into itself), and the usual `pactl`
    /// errors ([`VirtualMicError::PactlNotFound`],
    /// [`VirtualMicError::CommandFailed`], …) when the module cannot
    /// be loaded — e.g. the named source is not present.
    pub fn start(
        source_name: &str,
        sink_name: &str,
        latency_msec: u32,
    ) -> Result<Self, VirtualMicError> {
        let source_name = source_name.trim();
        let sink_name = sink_name.trim();
        if source_name.is_empty()
            || source_name == sink_name
            || source_name == format!("{sink_name}.monitor")
        {
            return Err(VirtualMicError::InvalidPassthroughSource(
                source_name.to_string(),
            ));
        }
        let latency_msec = if latency_msec == 0 {
            DEFAULT_LOOPBACK_LATENCY_MSEC
        } else {
            latency_msec
        };
        let args = loopback_module_args(source_name, sink_name, latency_msec);
        let output = run_pactl(&args)?;
        let module_id = parse_module_id_or_err(&output, &args)?;
        Ok(MicPassthrough {
            module_id,
            source_name: source_name.to_string(),
            sink_name: sink_name.to_string(),
            latency_msec,
        })
    }

    /// Starts listening in on a microphone chosen for `config`'s
    /// virtual sink: `requested` (a source name) when given, otherwise
    /// the sound server's default source (see [`default_source`]).
    /// The chosen source is validated with
    /// [`resolve_passthrough_source`], so naming the virtual
    /// microphone itself (or having it set as the server default) is
    /// a clean error instead of a feedback loop.
    pub fn start_from_default(
        config: &VirtualMicConfig,
        requested: Option<&str>,
    ) -> Result<Self, VirtualMicError> {
        let requested = requested.map(str::trim).filter(|name| !name.is_empty());
        let default = match requested {
            Some(_) => None,
            None => Some(default_source()?),
        };
        let source_name = resolve_passthrough_source(requested, config, default.as_deref())?;
        MicPassthrough::start(
            &source_name,
            &config.sink_name,
            DEFAULT_LOOPBACK_LATENCY_MSEC,
        )
    }

    /// Module index of the loaded `module-loopback`.
    pub fn module_id(&self) -> u32 {
        self.module_id
    }

    /// Name of the microphone being listened in on.
    pub fn source_name(&self) -> &str {
        &self.source_name
    }

    /// Name of the sink the microphone's output is copied into.
    pub fn sink_name(&self) -> &str {
        &self.sink_name
    }

    /// Loopback latency this relay was started with, in milliseconds.
    pub fn latency_msec(&self) -> u32 {
        self.latency_msec
    }

    /// Unloads the loopback module, stopping the relay. Call this
    /// before unloading the virtual microphone it feeds.
    pub fn stop(&self) -> Result<(), VirtualMicError> {
        unload_module(self.module_id)
    }
}

/// A `paplay` child process streaming the constant A4 tone, plus the
/// thread feeding it samples.
///
/// The feeder thread generates tone chunks with [`ToneGenerator`] and
/// writes them as raw `float32le` to `paplay`'s stdin. `paplay` is told the
/// sample rate/format/channels and, when a sink name is given, plays into
/// exactly that sink — which is how the tone reaches the virtual
/// microphone's sink (and from there its monitor/source).
///
/// Keep the player alive while streaming. [`stop`](A4PaplayPlayer::stop)
/// (or dropping the player) signals the thread, closes the pipe, and
/// waits for both the thread and `paplay` to exit; dropping never panics.
pub struct A4PaplayPlayer {
    child: Option<Child>,
    stop_requested: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl A4PaplayPlayer {
    /// Starts `paplay` streaming A4 at `sample_rate` Hz with peak
    /// `amplitude`. With `sink_name = Some(..)` the tone is played into
    /// that sink (the virtual microphone's sink); with `None` it goes to
    /// the sound server's default sink (audible through the speakers).
    ///
    /// # Errors
    ///
    /// [`VirtualMicError::PaplayNotFound`] when `paplay` is not installed
    /// and [`VirtualMicError::Io`] for other spawn failures. A missing or
    /// wrong sink surfaces as `paplay` writing errors to stderr (inherited)
    /// and exiting, which ends the feeder thread; check
    /// [`virtual_source_present`] / `pactl list sinks short` if no tone
    /// arrives at the virtual microphone.
    pub fn to_sink(
        sink_name: Option<&str>,
        sample_rate: u32,
        amplitude: f32,
    ) -> Result<Self, VirtualMicError> {
        let sample_rate = if sample_rate == 0 {
            DEFAULT_SAMPLE_RATE
        } else {
            sample_rate
        };
        let mut command = Command::new("paplay");
        command
            .args([
                "--raw",
                "--format=float32le",
                &format!("--rate={sample_rate}"),
                "--channels=1",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null());
        if let Some(sink_name) = sink_name {
            command.arg(format!("--device={sink_name}"));
        }
        let mut child = command.spawn().map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                VirtualMicError::PaplayNotFound(e)
            } else {
                VirtualMicError::Io(e)
            }
        })?;
        let mut stdin = match child.stdin.take() {
            Some(stdin) => stdin,
            None => {
                let _ = child.kill();
                return Err(VirtualMicError::Io(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "paplay stdin was not piped",
                )));
            }
        };
        let stop_requested = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop_requested);
        let thread = std::thread::spawn(move || {
            let mut generator = ToneGenerator::a4(sample_rate, amplitude);
            // ~10 ms per chunk keeps latency low without busy-writing.
            let chunk_samples = (sample_rate / 100).max(1) as usize;
            let mut chunk = vec![0.0f32; chunk_samples];
            while !thread_stop.load(Ordering::Relaxed) {
                generator.fill(&mut chunk);
                if stdin.write_all(&encode_f32le(&chunk)).is_err() {
                    break;
                }
            }
        });
        Ok(A4PaplayPlayer {
            child: Some(child),
            stop_requested,
            thread: Some(thread),
        })
    }

    /// Whether the feeder thread is still running (i.e. `paplay` has not
    /// exited and streaming was not stopped).
    pub fn is_streaming(&self) -> bool {
        self.thread
            .as_ref()
            .map(|thread| !thread.is_finished())
            .unwrap_or(false)
    }

    /// Stops streaming: signals the feeder thread, closes `paplay`'s
    /// stdin so it finishes and exits, and joins both.
    pub fn stop(mut self) -> Result<(), VirtualMicError> {
        self.shutdown()
    }

    fn shutdown(&mut self) -> Result<(), VirtualMicError> {
        self.stop_requested.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        if let Some(mut child) = self.child.take() {
            // Closing stdin (already taken by the thread, now finished)
            // lets paplay exit on EOF; wait for it rather than leaking a
            // zombie. Kill is only a backstop if it still has not exited.
            match child.wait() {
                Ok(_) => {}
                Err(e) => return Err(VirtualMicError::Io(e)),
            }
        }
        Ok(())
    }
}

impl Drop for A4PaplayPlayer {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

/// Whether the `paplay` executable is present and runs.
pub fn paplay_available() -> bool {
    Command::new("paplay")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Format a speaker output stream is actually running in. This is the
/// output-side counterpart of the `microphone` crate's `CaptureInfo`;
/// the generated tone itself is mono `f32` regardless.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaybackInfo {
    /// Name of the output device being played to.
    pub device_name: String,
    /// Sample rate in Hz (e.g. `48000`).
    pub sample_rate: u32,
    /// Channel count of the device stream.
    pub channels: u16,
    /// Device sample format as reported by the backend (e.g. `"f32"`).
    pub sample_format: String,
}

/// The constant A4 tone playing through the default output device
/// (speakers/headphones) via cpal — the fallback for when no virtual
/// microphone can be created (no sound server, or Windows, where a real
/// virtual mic needs a signed virtual-cable driver). A real microphone
/// nearby picks the tone up acoustically.
///
/// Keep the `A4Speaker` alive while playing — dropping it stops playback.
pub struct A4Speaker {
    _stream: cpal::Stream,
    info: PlaybackInfo,
}

impl A4Speaker {
    /// Starts playing the constant A4 tone (peak `amplitude`, sanitized
    /// like [`ToneGenerator`]) to the default output device, in the
    /// device's own sample rate/format/channel layout.
    ///
    /// # Errors
    ///
    /// Returns [`VirtualMicError::NoOutputDevice`] if there is no default
    /// output device, [`VirtualMicError::DeviceConfig`] if its
    /// configuration cannot be read, [`VirtualMicError::StreamBuild`] /
    /// [`VirtualMicError::StreamPlay`] if the stream cannot be opened or
    /// started, and [`VirtualMicError::UnsupportedSampleFormat`] for a
    /// device sample format this crate does not convert.
    pub fn start(amplitude: f32) -> Result<Self, VirtualMicError> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(VirtualMicError::NoOutputDevice)?;
        let device_name = match device.description() {
            Ok(description) => description.name().to_owned(),
            Err(_) => device.to_string(),
        };
        let supported = device
            .default_output_config()
            .map_err(VirtualMicError::DeviceConfig)?;
        let info = PlaybackInfo {
            device_name,
            sample_rate: supported.sample_rate(),
            channels: supported.channels(),
            sample_format: supported.sample_format().to_string(),
        };
        let channels = usize::from(info.channels.max(1));
        let amplitude = clamp_amplitude(amplitude);
        let format = supported.sample_format();
        let stream_config: cpal::StreamConfig = supported.into();
        let stream = match format {
            cpal::SampleFormat::I8 => {
                build_output_stream::<i8>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::I16 => {
                build_output_stream::<i16>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::I24 => {
                build_output_stream::<cpal::I24>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::I32 => {
                build_output_stream::<i32>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::I64 => {
                build_output_stream::<i64>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::U8 => {
                build_output_stream::<u8>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::U16 => {
                build_output_stream::<u16>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::U24 => {
                build_output_stream::<cpal::U24>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::U32 => {
                build_output_stream::<u32>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::U64 => {
                build_output_stream::<u64>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::F32 => {
                build_output_stream::<f32>(&device, stream_config, &info, channels, amplitude)
            }
            cpal::SampleFormat::F64 => {
                build_output_stream::<f64>(&device, stream_config, &info, channels, amplitude)
            }
            other => {
                return Err(VirtualMicError::UnsupportedSampleFormat(other.to_string()));
            }
        }?;
        stream.play().map_err(VirtualMicError::StreamPlay)?;
        Ok(A4Speaker {
            _stream: stream,
            info,
        })
    }

    /// What the playback stream is running in.
    pub fn info(&self) -> &PlaybackInfo {
        &self.info
    }
}

fn build_output_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    info: &PlaybackInfo,
    channels: usize,
    amplitude: f32,
) -> Result<cpal::Stream, VirtualMicError>
where
    T: cpal::SizedSample + Copy,
    T: cpal::FromSample<f32>,
{
    use cpal::traits::DeviceTrait;
    let mut generator = ToneGenerator::a4(info.sample_rate, amplitude);
    device
        .build_output_stream::<T, _, _>(
            config,
            move |data: &mut [T], _metadata| {
                for frame in data.chunks_mut(channels) {
                    let sample = T::from_sample(generator.next_sample());
                    for out in frame.iter_mut() {
                        *out = sample;
                    }
                }
            },
            |_error| {},
            None,
        )
        .map_err(VirtualMicError::StreamBuild)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()))
    }

    fn rms(samples: &[f32]) -> f32 {
        if samples.is_empty() {
            return 0.0;
        }
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn a4_generator_produces_440_hz_at_the_requested_amplitude() {
        let samples = generate_a4(48_000, 0.5, 48_000);
        assert_eq!(samples.len(), 48_000);
        assert!(
            (peak(&samples) - 0.5).abs() < 0.01,
            "peak {}",
            peak(&samples)
        );
        let expected_rms = 0.5 / std::f32::consts::SQRT_2;
        assert!(
            (rms(&samples) - expected_rms).abs() < 0.01,
            "rms {}",
            rms(&samples)
        );
        let estimated = estimate_frequency(&samples, 48_000);
        assert!(
            (estimated - A4_FREQUENCY_HZ).abs() < 5.0,
            "estimated {estimated} Hz"
        );
    }

    #[test]
    fn estimate_frequency_distinguishes_notes_and_silence() {
        let a3 = generate_tone(220.0, 44_100, 0.4, 44_100);
        assert!((estimate_frequency(&a3, 44_100) - 220.0).abs() < 5.0);
        assert_eq!(estimate_frequency(&[0.0; 1024], 48_000), 0.0);
        assert_eq!(estimate_frequency(&[], 48_000), 0.0);
        assert_eq!(estimate_frequency(&[0.5, -0.5], 0), 0.0);
    }

    #[test]
    fn phase_continues_across_chunks_without_restarting() {
        let one_shot = generate_a4(48_000, 0.5, 1_000);
        let mut generator = ToneGenerator::a4(48_000, 0.5);
        let mut chunked = Vec::new();
        let mut chunk = [0.0f32; 100];
        for _ in 0..10 {
            generator.fill(&mut chunk);
            chunked.extend_from_slice(&chunk);
        }
        assert_eq!(chunked.len(), one_shot.len());
        for (expected, actual) in one_shot.iter().zip(&chunked) {
            assert!((expected - actual).abs() < 1e-6);
        }
    }

    #[test]
    fn generator_sanitizes_invalid_parameters() {
        let generator = ToneGenerator::new(0.0, 0, f32::NAN);
        assert_eq!(generator.frequency_hz(), A4_FREQUENCY_HZ);
        assert_eq!(generator.sample_rate(), DEFAULT_SAMPLE_RATE);
        assert_eq!(generator.amplitude(), DEFAULT_AMPLITUDE);

        let loud = ToneGenerator::new(-10.0, 48_000, 5.0);
        assert_eq!(loud.frequency_hz(), A4_FREQUENCY_HZ);
        assert_eq!(loud.amplitude(), 1.0);

        let silent = ToneGenerator::a4(48_000, -1.0);
        assert_eq!(silent.amplitude(), 0.0);
        assert!(generate_a4(48_000, 0.0, 64).iter().all(|s| *s == 0.0));
    }

    #[test]
    fn fill_interleaved_duplicates_each_sample_across_channels() {
        let mut generator = ToneGenerator::a4(48_000, 0.5);
        let mut stereo = [0.0f32; 10];
        generator.fill_interleaved(&mut stereo, 2);
        let mono = generate_a4(48_000, 0.5, 5);
        for (frame, expected) in stereo.chunks(2).zip(&mono) {
            assert_eq!(frame[0], frame[1]);
            assert!((frame[0] - expected).abs() < 1e-6);
        }

        // Zero channels is treated as mono instead of panicking.
        let mut generator = ToneGenerator::a4(48_000, 0.5);
        let mut buffer = [0.0f32; 3];
        generator.fill_interleaved(&mut buffer, 0);
        assert!(buffer.iter().any(|s| *s != 0.0));
    }

    #[test]
    fn phase_stays_bounded_over_a_long_stream() {
        let mut generator = ToneGenerator::a4(48_000, 0.5);
        let mut chunk = [0.0f32; 4_800];
        for _ in 0..100 {
            generator.fill(&mut chunk);
        }
        assert!(generator.phase_cycles >= 0.0 && generator.phase_cycles < 1.0);
        assert!(chunk.iter().all(|s| s.abs() <= 0.5 + 1e-6));
    }

    #[test]
    fn wav_bytes_have_a_valid_header_and_audible_a4() {
        let wav = a4_wav_bytes(48_000, 0.5, 1.0);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");
        let riff_size = u32::from_le_bytes(wav[4..8].try_into().unwrap());
        assert_eq!(riff_size as usize, wav.len() - 8);
        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(data_size, wav.len() - 44);
        assert_eq!(data_size, 48_000 * 2);

        let samples: Vec<f32> = wav[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b) as f32 / i16::MAX as f32)
            .collect();
        assert!(peak(&samples) > 0.49, "peak {}", peak(&samples));
        let estimated = estimate_frequency(&samples, 48_000);
        assert!((estimated - 440.0).abs() < 5.0, "estimated {estimated} Hz");
    }

    #[test]
    fn wav_bytes_sanitize_rate_and_duration() {
        // Zero rate falls back to the default; bogus durations are empty.
        assert_eq!(a4_wav_bytes(0, 0.5, 1.0).len(), 44 + 48_000 * 2);
        assert_eq!(a4_wav_bytes(48_000, 0.5, 0.0).len(), 44);
        assert_eq!(a4_wav_bytes(48_000, 0.5, f32::NAN).len(), 44);
        assert_eq!(a4_wav_bytes(48_000, 0.5, -1.0).len(), 44);
    }

    #[test]
    fn encode_f32le_round_trips_samples() {
        let samples = [0.0f32, 0.5, -0.25, 1.0];
        let bytes = encode_f32le(&samples);
        assert_eq!(bytes.len(), samples.len() * 4);
        for (i, sample) in samples.iter().enumerate() {
            let decoded = f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
            assert_eq!(decoded, *sample);
        }
    }

    #[test]
    fn config_builds_null_sink_and_remap_source_arguments() {
        let config = VirtualMicConfig::default();
        assert_eq!(config.sink_name, VIRTUAL_SINK_NAME);
        assert_eq!(config.source_name, VIRTUAL_SOURCE_NAME);
        assert_eq!(config.monitor_source_name(), "a4_virtual_mic_sink.monitor");

        let sink_args = config.null_sink_args();
        assert_eq!(sink_args[0], "load-module");
        assert_eq!(sink_args[1], "module-null-sink");
        assert!(sink_args
            .iter()
            .any(|a| a == "sink_name=a4_virtual_mic_sink"));
        assert!(sink_args
            .iter()
            .any(|a| a.contains("device.description=A4_Virtual_Microphone")));

        let source_args = config.remap_source_args();
        assert_eq!(source_args[0], "load-module");
        assert_eq!(source_args[1], "module-remap-source");
        assert!(source_args
            .iter()
            .any(|a| a == "master=a4_virtual_mic_sink.monitor"));
        assert!(source_args
            .iter()
            .any(|a| a == "source_name=a4_virtual_mic"));
    }

    #[test]
    fn custom_config_names_flow_into_arguments() {
        let config = VirtualMicConfig {
            sink_name: "test_sink".to_string(),
            source_name: "test_mic".to_string(),
            description: "Test Mic".to_string(),
        };
        assert_eq!(config.monitor_source_name(), "test_sink.monitor");
        assert!(config
            .null_sink_args()
            .iter()
            .any(|a| a == "sink_name=test_sink"));
        assert!(config
            .remap_source_args()
            .iter()
            .any(|a| a == "master=test_sink.monitor"));
    }

    #[test]
    fn pactl_safe_description_replaces_spaces_commas_and_quotes() {
        assert_eq!(
            pactl_safe_description("A4 Virtual Microphone"),
            "A4_Virtual_Microphone"
        );
        assert_eq!(pactl_safe_description("a,b\"c\td"), "a_b_c_d");
        assert_eq!(pactl_safe_description("clean-name_1"), "clean-name_1");
    }

    #[test]
    fn parse_module_id_reads_pactl_output() {
        assert_eq!(parse_module_id("7\n"), Some(7));
        assert_eq!(parse_module_id(" 42 \n"), Some(42));
        assert_eq!(parse_module_id(""), None);
        assert_eq!(parse_module_id("error\n"), None);
    }

    #[test]
    fn virtual_mic_module_ids_find_ours_source_first() {
        let listing = "\
0\tmodule-device-restore\t\n\
5\tmodule-null-sink\tsink_name=other_sink sink_properties=device.description=Other\n\
6\tmodule-null-sink\tsink_name=a4_virtual_mic_sink sink_properties=device.description=A4 Virtual Microphone\n\
7\tmodule-remap-source\tmaster=a4_virtual_mic_sink.monitor source_name=a4_virtual_mic source_properties=device.description=A4 Virtual Microphone\n\
8\tmodule-loopback\tsource=somewhere\n";
        let config = VirtualMicConfig::default();
        assert_eq!(virtual_mic_module_ids(listing, &config), vec![7, 6]);
        assert!(virtual_mic_module_ids("", &config).is_empty());
        assert!(virtual_mic_module_ids("garbage line\n", &config).is_empty());
    }

    #[test]
    fn list_contains_source_matches_the_name_column() {
        let listing = "\
0\talsa_output.test.analog-stereo.monitor\tmodule-alsa-card.c\ts16le 2ch 48000hz\tRUNNING\n\
1\ta4_virtual_mic\tmodule-remap-source.c\ts16le 2ch 48000hz\tIDLE\n";
        assert!(list_contains_source(listing, "a4_virtual_mic"));
        assert!(!list_contains_source(listing, "a4_virtual_mi"));
        assert!(!list_contains_source(listing, "missing"));
        assert!(!list_contains_source("", "a4_virtual_mic"));
    }

    #[test]
    fn parse_source_names_reads_the_name_column_in_order() {
        let listing = "\
0\talsa_output.test.analog-stereo.monitor\tmodule-alsa-card.c\ts16le 2ch 48000hz\tRUNNING\n\
1\talsa_input.test.mono\tmodule-alsa-card.c\ts16le 1ch 44100hz\tIDLE\n";
        assert_eq!(
            parse_source_names(listing),
            vec![
                "alsa_output.test.analog-stereo.monitor".to_string(),
                "alsa_input.test.mono".to_string(),
            ]
        );
        assert!(parse_source_names("").is_empty());
        assert!(parse_source_names("garbage\n").is_empty());
    }

    #[test]
    fn parse_default_source_reads_pactl_info_output() {
        let info = "\
Server String: /run/user/1000/pulse/native\n\
Default Sink: alsa_output.test\n\
Default Source: alsa_input.test.mono\n";
        assert_eq!(
            parse_default_source(info),
            Some("alsa_input.test.mono".to_string())
        );
        assert_eq!(parse_default_source("Default Source: \n"), None);
        assert_eq!(parse_default_source("nope\n"), None);
        assert_eq!(parse_default_source(""), None);
    }

    #[test]
    fn resolve_passthrough_source_prefers_the_requested_microphone() {
        let config = VirtualMicConfig::default();
        assert_eq!(
            resolve_passthrough_source(Some(" usb_mic "), &config, Some("default_mic"))
                .expect("requested source wins"),
            "usb_mic"
        );
        // Blank requests fall back to the server default source.
        for blank in [None, Some(""), Some("  ")] {
            assert_eq!(
                resolve_passthrough_source(blank, &config, Some("default_mic"))
                    .expect("default source used"),
                "default_mic"
            );
        }
        assert!(matches!(
            resolve_passthrough_source(None, &config, None),
            Err(VirtualMicError::NoMicrophoneSource)
        ));
    }

    #[test]
    fn resolve_passthrough_source_rejects_the_virtual_microphone_itself() {
        let config = VirtualMicConfig::default();
        for own in [
            "a4_virtual_mic",
            "a4_virtual_mic_sink",
            "a4_virtual_mic_sink.monitor",
        ] {
            assert!(
                matches!(
                    resolve_passthrough_source(Some(own), &config, Some("real_mic")),
                    Err(VirtualMicError::InvalidPassthroughSource(_))
                ),
                "{own} must be rejected when requested"
            );
            assert!(
                matches!(
                    resolve_passthrough_source(None, &config, Some(own)),
                    Err(VirtualMicError::InvalidPassthroughSource(_))
                ),
                "{own} must be rejected as the server default"
            );
        }
    }

    #[test]
    fn loopback_module_args_copy_the_microphone_into_the_virtual_sink() {
        let args = loopback_module_args("usb_mic", "a4_virtual_mic_sink", 30);
        assert_eq!(args[0], "load-module");
        assert_eq!(args[1], "module-loopback");
        assert!(args.iter().any(|a| a == "source=usb_mic"));
        assert!(args.iter().any(|a| a == "sink=a4_virtual_mic_sink"));
        assert!(args.iter().any(|a| a == "latency_msec=30"));
        // Zero latency means "use the default".
        let defaulted = loopback_module_args("usb_mic", "a4_virtual_mic_sink", 0);
        assert!(defaulted
            .iter()
            .any(|a| *a == format!("latency_msec={DEFAULT_LOOPBACK_LATENCY_MSEC}")));
    }

    #[test]
    fn passthrough_start_with_a_self_source_is_a_clean_error() {
        // Rejected before any pactl call, so this holds on every machine.
        assert!(matches!(
            MicPassthrough::start("", "a4_virtual_mic_sink", 0),
            Err(VirtualMicError::InvalidPassthroughSource(_))
        ));
        assert!(matches!(
            MicPassthrough::start("a4_virtual_mic_sink", "a4_virtual_mic_sink", 0),
            Err(VirtualMicError::InvalidPassthroughSource(_))
        ));
        assert!(matches!(
            MicPassthrough::start("a4_virtual_mic_sink.monitor", "a4_virtual_mic_sink", 0),
            Err(VirtualMicError::InvalidPassthroughSource(_))
        ));
    }

    #[test]
    fn passthrough_start_without_a_sound_server_is_a_clean_error() {
        // Environment-dependent like `create_without_pactl_is_a_clean_error`:
        // without pactl/a server this must be a clean error, never a panic.
        match MicPassthrough::start("__no_such_microphone__", VIRTUAL_SINK_NAME, 0) {
            Ok(relay) => {
                let _ = relay.stop();
            }
            Err(error) => {
                if !pactl_available() {
                    assert!(
                        matches!(
                            error,
                            VirtualMicError::PactlNotFound(_)
                                | VirtualMicError::UnsupportedPlatform
                        ),
                        "unexpected error without pactl: {error:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn virtual_mic_module_ids_unload_loopbacks_first() {
        let listing = "\
6\tmodule-null-sink\tsink_name=a4_virtual_mic_sink sink_properties=device.description=A4 Virtual Microphone\n\
7\tmodule-remap-source\tmaster=a4_virtual_mic_sink.monitor source_name=a4_virtual_mic source_properties=device.description=A4 Virtual Microphone\n\
9\tmodule-loopback\tsource=usb_mic sink=a4_virtual_mic_sink latency_msec=50\n\
10\tmodule-loopback\tsource=other_mic sink=some_other_sink\n";
        let config = VirtualMicConfig::default();
        assert_eq!(virtual_mic_module_ids(listing, &config), vec![9, 7, 6]);
    }

    #[test]
    fn tool_detection_never_panics_without_a_sound_server() {
        // Results depend on the machine (tools may or may not be
        // installed); the contract is only "no panic, plain bool".
        let _ = pactl_available();
        let _ = paplay_available();
        let _ = server_reachable();
        let _ = virtual_source_present(VIRTUAL_SOURCE_NAME);
    }

    #[test]
    fn create_without_pactl_is_a_clean_error() {
        // Environment-dependent: with pactl + a server this succeeds (and
        // must be cleaned up); without them it must be a clean error.
        match VirtualMicrophone::create(&VirtualMicConfig::default()) {
            Ok(mic) => {
                let _ = mic.stop();
            }
            Err(error) => {
                if !pactl_available() {
                    assert!(
                        matches!(
                            error,
                            VirtualMicError::PactlNotFound(_)
                                | VirtualMicError::UnsupportedPlatform
                        ),
                        "unexpected error without pactl: {error:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn speaker_start_never_panics_without_hardware() {
        match A4Speaker::start(DEFAULT_AMPLITUDE) {
            Ok(speaker) => {
                assert!(speaker.info().sample_rate > 0);
                assert!(speaker.info().channels >= 1);
            }
            Err(_) => {
                // No output device on this machine (headless CI): fine.
            }
        }
    }

    #[test]
    fn paplay_player_without_paplay_is_a_clean_error() {
        match A4PaplayPlayer::to_sink(None, DEFAULT_SAMPLE_RATE, DEFAULT_AMPLITUDE) {
            Ok(player) => {
                let _ = player.stop();
            }
            Err(error) => {
                if !paplay_available() {
                    assert!(
                        matches!(error, VirtualMicError::PaplayNotFound(_)),
                        "unexpected error without paplay: {error:?}"
                    );
                }
            }
        }
    }
}
