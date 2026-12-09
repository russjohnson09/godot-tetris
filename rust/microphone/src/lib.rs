//! `microphone` — a small, sharable library for detecting microphone inputs.
//!
//! It answers the three questions a caller usually has about a microphone:
//!
//! 1. **Is a microphone present?** — [`list_input_devices`],
//!    [`default_input_device`] and [`has_microphone`] enumerate the system's
//!    audio *input* devices.
//! 2. **Is it picking up sound right now?** — [`record_for`] captures mono
//!    `f32` samples from the default microphone for a few seconds and
//!    [`detect_for`] summarizes them; or hold a [`MicrophoneCapture`] stream
//!    open and poll chunks as they arrive.
//! 3. **Was that speech / noise / silence?** — [`peak_amplitude`],
//!    [`rms_level`], [`detect_speech`] and the stateful [`LevelDetector`]
//!    measure a buffer of samples. These are pure functions: they work on
//!    any `&[f32]` (for example samples recorded elsewhere) and need no
//!    audio hardware, which is also what the unit tests exercise.
//!
//! All device access goes through the [`cpal`](https://crates.io/crates/cpal)
//! crate, so the same code runs on the supported platforms:
//!
//! - **Ubuntu / Linux** — cpal's ALSA backend. On a modern Ubuntu desktop
//!   the ALSA `default` device is provided by PipeWire (`pipewire-alsa`)
//!   or PulseAudio (`pulseaudio` module-alsa), so capture routes through
//!   the desktop sound server with no extra configuration. Building needs
//!   the ALSA development package, `sudo apt install libasound2-dev`.
//!   Compiling with `--features pipewire` (needs `libpipewire-0.3-dev`) or
//!   `--features pulseaudio` (needs `libpulse-dev`) makes cpal prefer that
//!   native host whenever its server is running.
//! - **Windows** — cpal's WASAPI backend, which ships with Windows; no
//!   extra SDK or driver is needed for the default microphone.
//!
//! The crate is built as both a shared library (`cdylib` —
//! `.so`/`.dll`/`.dylib`) and a normal Rust library (`rlib`), so other
//! projects can either depend on it as a crate or load the shared object,
//! like `rust/soundboard`.
//!
//! # Example
//!
//! ```no_run
//! use microphone::{detect_for, has_microphone};
//! use std::time::Duration;
//!
//! if has_microphone() {
//!     // Listen for 3 seconds and report whether anything speech-like was
//!     // picked up (normalized RMS at or above the threshold read as speech).
//!     let level = detect_for(Duration::from_secs(3), microphone::DEFAULT_THRESHOLD_RMS)?;
//!     println!("peak={:.3} rms={:.3} speech={}", level.peak, level.rms, level.speech_active);
//! }
//! # Ok::<(), microphone::MicrophoneError>(())
//! ```
//!
//! Errors are reported as [`MicrophoneError`]; on a machine with no
//! microphone (a headless server, a CI runner, ...) detection simply
//! reports "no input device" instead of failing to build or panicking.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use std::fmt;
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender, TryRecvError};
use std::time::{Duration, Instant};

/// Default RMS level (normalized `f32` samples, silence = `0.0`) at or
/// above which a buffer counts as speech-like sound. A reasonable starting
/// point for a typical desktop microphone speaking at normal volume; raise
/// it in a noisy room, lower it for a quiet or distant source.
pub const DEFAULT_THRESHOLD_RMS: f32 = 0.01;

/// Errors that can occur while enumerating devices or capturing audio.
#[derive(Debug)]
pub enum MicrophoneError {
    /// No audio input device (microphone) is available.
    NoInputDevice,
    /// Enumerating the system's input devices failed.
    DeviceEnumeration(cpal::Error),
    /// Getting the input configuration of a device failed.
    DeviceConfig(cpal::Error),
    /// Building the capture stream failed (unsupported configuration,
    /// device busy, permission denied, ...).
    StreamBuild(cpal::Error),
    /// Starting the capture stream failed.
    StreamPlay(cpal::Error),
    /// The device's sample format is not one this library converts.
    UnsupportedSampleFormat(String),
    /// No input device matching the requested identifier is present.
    DeviceNotFound(String),
}

impl fmt::Display for MicrophoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MicrophoneError::NoInputDevice => write!(f, "no microphone/input device found"),
            MicrophoneError::DeviceEnumeration(e) => {
                write!(f, "could not enumerate input devices: {e}")
            }
            MicrophoneError::DeviceConfig(e) => {
                write!(f, "could not get input device configuration: {e}")
            }
            MicrophoneError::StreamBuild(e) => write!(f, "could not open microphone stream: {e}"),
            MicrophoneError::StreamPlay(e) => write!(f, "could not start microphone stream: {e}"),
            MicrophoneError::UnsupportedSampleFormat(format) => {
                write!(f, "unsupported microphone sample format: {format}")
            }
            MicrophoneError::DeviceNotFound(id) => write!(f, "no input device with id '{id}'"),
        }
    }
}

impl std::error::Error for MicrophoneError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MicrophoneError::NoInputDevice | MicrophoneError::DeviceNotFound(_)
            | MicrophoneError::UnsupportedSampleFormat(_) => None,
            MicrophoneError::DeviceEnumeration(e)
            | MicrophoneError::DeviceConfig(e)
            | MicrophoneError::StreamBuild(e)
            | MicrophoneError::StreamPlay(e) => Some(e),
        }
    }
}

/// One audio input device (typically a microphone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputDeviceInfo {
    /// Human-readable device name.
    pub name: String,
    /// Platform device identifier, as reported by the audio backend.
    /// Stable enough to recognize the same device across runs on one
    /// machine; format is backend-specific (an ALSA card/device name on
    /// Ubuntu, a WASAPI endpoint id on Windows).
    pub id: String,
    /// Whether this is the system's default input device.
    pub is_default: bool,
}

fn device_info(device: &cpal::Device, is_default: bool) -> InputDeviceInfo {
    let name = match device.description() {
        Ok(description) => description.name().to_owned(),
        Err(_) => device.to_string(),
    };
    let id = device.id().map(|id| id.to_string()).unwrap_or_default();
    InputDeviceInfo {
        name,
        id,
        is_default,
    }
}

/// Lists every audio input device (microphone) on this system, marking the
/// default one.
///
/// An empty vector means no input device was found — the normal result on
/// a machine without a microphone or sound hardware (see
/// [`has_microphone`]). ALSA's virtual `null` device is not listed: it is
/// a silence generator/discarder present even with no sound hardware, so
/// it is never a real microphone input.
///
/// # Errors
///
/// Returns [`MicrophoneError::DeviceEnumeration`] if the audio backend
/// itself cannot be queried.
pub fn list_input_devices() -> Result<Vec<InputDeviceInfo>, MicrophoneError> {
    let host = cpal::default_host();
    let default_id = host
        .default_input_device()
        .and_then(|device| device.id().ok())
        .map(|id| id.to_string());
    let devices = host
        .input_devices()
        .map_err(MicrophoneError::DeviceEnumeration)?;
    Ok(devices
        .filter_map(|device| {
            let info = device_info(&device, false);
            if is_alsa_null_device(&info.id) {
                return None;
            }
            let is_default = !info.id.is_empty() && default_id.as_deref() == Some(info.id.as_str());
            Some(InputDeviceInfo { is_default, ..info })
        })
        .collect())
}

/// Whether `id` is ALSA's built-in virtual `null` PCM device (discards
/// playback samples, generates silence on capture). It exists on systems
/// with no sound hardware at all, which is exactly where "is a microphone
/// present?" must answer no.
fn is_alsa_null_device(id: &str) -> bool {
    id == "alsa:null"
}

/// The system's default input device (microphone).
///
/// # Errors
///
/// Returns [`MicrophoneError::NoInputDevice`] when the system has no
/// default input device.
pub fn default_input_device() -> Result<InputDeviceInfo, MicrophoneError> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or(MicrophoneError::NoInputDevice)?;
    let mut info = device_info(&device, true);
    if let Ok(id) = device.id() {
        info.id = id.to_string();
    }
    Ok(info)
}

/// Whether any microphone/input device is available on this system.
///
/// This is the quick "is a mic plugged in?" check; it never panics and
/// simply reports `false` when the backend cannot be queried.
pub fn has_microphone() -> bool {
    match list_input_devices() {
        Ok(devices) => !devices.is_empty(),
        Err(_) => false,
    }
}

/// Peak absolute amplitude of `samples` (normalized `f32`, so `1.0` is
/// full scale). Returns `0.0` for an empty or silent buffer.
pub fn peak_amplitude(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()))
}

/// RMS (root mean square) level of `samples` — the usual measure of how
/// loud a buffer is overall. Returns `0.0` for an empty buffer.
pub fn rms_level(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let mean_square = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
    mean_square.sqrt()
}

/// Whether `samples` contain speech-like sound: a non-silent buffer whose
/// RMS level is at or above `threshold_rms` (see
/// [`DEFAULT_THRESHOLD_RMS`]). Pure silence is never speech, even with a
/// threshold of `0`.
pub fn detect_speech(samples: &[f32], threshold_rms: f32) -> bool {
    let rms = rms_level(samples);
    rms > 0.0 && rms >= threshold_rms
}

/// The measured level of one buffer of audio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioLevel {
    /// Peak absolute amplitude; see [`peak_amplitude`].
    pub peak: f32,
    /// RMS level; see [`rms_level`].
    pub rms: f32,
    /// Whether this buffer (possibly aided by the detector's hangover, see
    /// [`LevelDetector`]) counts as speech-like sound.
    pub speech_active: bool,
}

/// A stateful speech/silence detector for a stream of audio buffers.
///
/// Feed it successive chunks with [`update`](LevelDetector::update) — for
/// example the chunks arriving from a [`MicrophoneCapture`] — and it
/// reports each chunk's level plus whether speech is active. An optional
/// *hangover* keeps `speech_active` set for a few silent chunks after
/// speech ends, which bridges the short pauses between words; without it
/// the flag simply follows [`detect_speech`] per chunk.
#[derive(Clone, Debug)]
pub struct LevelDetector {
    threshold_rms: f32,
    hangover_frames: usize,
    silent_frames: usize,
    saw_speech: bool,
}

impl LevelDetector {
    /// Creates a detector with no hangover: a chunk is speech exactly when
    /// [`detect_speech`] says so.
    pub fn new(threshold_rms: f32) -> Self {
        LevelDetector {
            threshold_rms,
            hangover_frames: 0,
            silent_frames: 0,
            saw_speech: false,
        }
    }

    /// Creates a detector that keeps reporting speech for
    /// `hangover_frames` silent chunks after the last loud chunk.
    pub fn with_hangover(threshold_rms: f32, hangover_frames: usize) -> Self {
        LevelDetector {
            threshold_rms,
            hangover_frames,
            silent_frames: 0,
            saw_speech: false,
        }
    }

    /// The RMS threshold this detector was created with.
    pub fn threshold_rms(&self) -> f32 {
        self.threshold_rms
    }

    /// Measures one chunk of audio and updates the speech/silence state.
    pub fn update(&mut self, samples: &[f32]) -> AudioLevel {
        if detect_speech(samples, self.threshold_rms) {
            self.silent_frames = 0;
            self.saw_speech = true;
        } else {
            self.silent_frames = self.silent_frames.saturating_add(1);
        }
        AudioLevel {
            peak: peak_amplitude(samples),
            rms: rms_level(samples),
            speech_active: self.saw_speech && self.silent_frames <= self.hangover_frames,
        }
    }

    /// Clears the hangover state, as if newly created.
    pub fn reset(&mut self) {
        self.silent_frames = 0;
        self.saw_speech = false;
    }
}

impl Default for LevelDetector {
    /// A detector using [`DEFAULT_THRESHOLD_RMS`] and no hangover.
    fn default() -> Self {
        LevelDetector::new(DEFAULT_THRESHOLD_RMS)
    }
}

/// Format a capture stream is actually running in. All samples delivered
/// by this library are converted to mono `f32` regardless of the device's
/// native format; these fields describe the device stream itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureInfo {
    /// Name of the device being captured from.
    pub device_name: String,
    /// Sample rate in Hz (e.g. `48000`).
    pub sample_rate: u32,
    /// Channel count of the device stream (captured audio is downmixed to
    /// mono before delivery).
    pub channels: u16,
    /// Device sample format as reported by the backend (e.g. `"f32"`,
    /// `"i16"`).
    pub sample_format: String,
}

/// An open capture stream from the default microphone.
///
/// Capture starts on creation and runs on the audio backend's thread;
/// chunks of mono `f32` samples arrive on an internal channel. Keep the
/// `MicrophoneCapture` alive while capturing — dropping it stops capture.
/// The callback never blocks waiting for the consumer: if chunks arrive
/// faster than they are read, excess chunks are dropped rather than
/// stalling the audio thread.
pub struct MicrophoneCapture {
    _stream: cpal::Stream,
    receiver: Receiver<Vec<f32>>,
    info: CaptureInfo,
}

impl MicrophoneCapture {
    /// Starts capturing from the default input device, using its default
    /// stream configuration.
    ///
    /// # Errors
    ///
    /// Returns [`MicrophoneError::NoInputDevice`] if there is no default
    /// microphone, [`MicrophoneError::DeviceConfig`] if its configuration
    /// cannot be read, [`MicrophoneError::StreamBuild`] /
    /// [`MicrophoneError::StreamPlay`] if the stream cannot be opened or
    /// started, and [`MicrophoneError::UnsupportedSampleFormat`] for a
    /// device sample format this library does not convert.
    pub fn start() -> Result<Self, MicrophoneError> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or(MicrophoneError::NoInputDevice)?;
        MicrophoneCapture::from_device(&device)
    }

    /// Starts capturing from the input device whose backend id is
    /// `device_id` (as reported by [`InputDeviceInfo::id`]).
    ///
    /// # Errors
    ///
    /// Returns [`MicrophoneError::DeviceEnumeration`] if the device list
    /// cannot be queried, and [`MicrophoneError::DeviceNotFound`] if no
    /// device carries the id.
    pub fn start_from_id(device_id: &str) -> Result<Self, MicrophoneError> {
        let host = cpal::default_host();
        let devices = host
            .input_devices()
            .map_err(MicrophoneError::DeviceEnumeration)?;
        let device = devices
            .into_iter()
            .find(|device| {
                device
                    .id()
                    .map(|id| id.to_string() == device_id)
                    .unwrap_or(false)
            })
            .ok_or_else(|| MicrophoneError::DeviceNotFound(device_id.to_string()))?;
        MicrophoneCapture::from_device(&device)
    }

    /// Builds and starts a capture stream for the given input device,
    /// using its default stream configuration.
    fn from_device(device: &cpal::Device) -> Result<Self, MicrophoneError> {
        let supported = device
            .default_input_config()
            .map_err(MicrophoneError::DeviceConfig)?;
        let info = CaptureInfo {
            device_name: device_info(device, true).name,
            sample_rate: supported.sample_rate(),
            channels: supported.channels(),
            sample_format: supported.sample_format().to_string(),
        };
        let channels = usize::from(info.channels.max(1));
        let (sender, receiver) = sync_channel::<Vec<f32>>(64);
        let format = supported.sample_format();
        let stream_config: cpal::StreamConfig = supported.into();
        let stream = match format {
            SampleFormat::I8 => build_stream::<i8>(device, stream_config, sender, channels),
            SampleFormat::I16 => build_stream::<i16>(device, stream_config, sender, channels),
            SampleFormat::I24 => {
                build_stream::<cpal::I24>(device, stream_config, sender, channels)
            }
            SampleFormat::I32 => build_stream::<i32>(device, stream_config, sender, channels),
            SampleFormat::I64 => build_stream::<i64>(device, stream_config, sender, channels),
            SampleFormat::U8 => build_stream::<u8>(device, stream_config, sender, channels),
            SampleFormat::U16 => build_stream::<u16>(device, stream_config, sender, channels),
            SampleFormat::U24 => build_stream::<cpal::U24>(device, stream_config, sender, channels),
            SampleFormat::U32 => build_stream::<u32>(device, stream_config, sender, channels),
            SampleFormat::U64 => build_stream::<u64>(device, stream_config, sender, channels),
            SampleFormat::F32 => build_stream::<f32>(device, stream_config, sender, channels),
            SampleFormat::F64 => build_stream::<f64>(device, stream_config, sender, channels),
            other => Err(MicrophoneError::UnsupportedSampleFormat(other.to_string())),
        }?;
        stream.play().map_err(MicrophoneError::StreamPlay)?;
        Ok(MicrophoneCapture {
            _stream: stream,
            receiver,
            info,
        })
    }

    /// What the capture stream is running in.
    pub fn info(&self) -> &CaptureInfo {
        &self.info
    }

    /// Takes the next captured chunk if one is already available.
    ///
    /// Returns `Err(TryRecvError::Empty)` when no chunk has arrived yet
    /// and `Err(TryRecvError::Disconnected)` when the stream has ended
    /// (device removed or this capture dropped elsewhere).
    pub fn try_recv(&self) -> Result<Vec<f32>, TryRecvError> {
        self.receiver.try_recv()
    }

    /// Blocks until the next captured chunk arrives, or the stream ends.
    ///
    /// Returns `None` if the stream has ended.
    pub fn recv(&self) -> Option<Vec<f32>> {
        self.receiver.recv().ok()
    }

    /// Blocks up to `timeout` for the next captured chunk.
    ///
    /// Returns `Err(RecvTimeoutError::Timeout)` if none arrives in time
    /// and `Err(RecvTimeoutError::Disconnected)` if the stream has ended.
    pub fn recv_timeout(&self, timeout: Duration) -> Result<Vec<f32>, RecvTimeoutError> {
        self.receiver.recv_timeout(timeout)
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    sender: SyncSender<Vec<f32>>,
    channels: usize,
) -> Result<cpal::Stream, MicrophoneError>
where
    T: SizedSample + Copy,
    f32: FromSample<T>,
{
    device
        .build_input_stream::<T, _, _>(
            config,
            move |data: &[T], _metadata| {
                let mono = downmix_to_mono(data, channels);
                let _ = sender.try_send(mono);
            },
            |_error| {},
            None,
        )
        .map_err(MicrophoneError::StreamBuild)
}

/// Converts interleaved device samples of any format to mono, normalized
/// `f32` (`-1.0..=1.0`) in the range listeners expect: multi-channel
/// frames are averaged, integer silence (`0`, or the unsigned midpoint)
/// maps to `0.0`, and full-scale values map to `1.0`/`-1.0`.
fn downmix_to_mono<T>(data: &[T], channels: usize) -> Vec<f32>
where
    T: Copy,
    f32: FromSample<T>,
{
    let channels = channels.max(1);
    data.chunks(channels)
        .map(|frame| {
            let sum: f32 = frame.iter().map(|s| f32::from_sample(*s)).sum();
            sum / frame.len() as f32
        })
        .collect()
}

/// Records mono `f32` samples from the default microphone for `duration`,
/// then stops and returns everything captured.
///
/// The result may contain slightly fewer samples than `duration` implies
/// if the device delivers them slowly; on a machine without a microphone
/// this returns [`MicrophoneError::NoInputDevice`] instead.
pub fn record_for(duration: Duration) -> Result<Vec<f32>, MicrophoneError> {
    let capture = MicrophoneCapture::start()?;
    let deadline = Instant::now() + duration;
    let mut samples = Vec::new();
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        if remaining.is_zero() {
            break;
        }
        match capture.recv_timeout(remaining) {
            Ok(chunk) => samples.extend_from_slice(&chunk),
            Err(_) => break,
        }
    }
    Ok(samples)
}

/// Listens to the default microphone for `duration` and summarizes what
/// was heard: peak and RMS level, plus whether a buffer with
/// [`rms_level`] at or above `threshold_rms` was detected
/// ([`detect_speech`]).
pub fn detect_for(duration: Duration, threshold_rms: f32) -> Result<AudioLevel, MicrophoneError> {
    let samples = record_for(duration)?;
    Ok(AudioLevel {
        peak: peak_amplitude(&samples),
        rms: rms_level(&samples),
        speech_active: detect_speech(&samples, threshold_rms),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_wave(amplitude: f32, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|i| amplitude * (2.0 * std::f32::consts::PI * i as f32 / samples as f32).sin())
            .collect()
    }

    #[test]
    fn peak_amplitude_of_empty_and_silence_is_zero() {
        assert_eq!(peak_amplitude(&[]), 0.0);
        assert_eq!(peak_amplitude(&[0.0, 0.0, 0.0]), 0.0);
    }

    #[test]
    fn peak_amplitude_uses_largest_absolute_value() {
        assert!((peak_amplitude(&[0.1, -0.9, 0.4]) - 0.9).abs() < 1e-6);
    }

    #[test]
    fn rms_level_of_empty_is_zero() {
        assert_eq!(rms_level(&[]), 0.0);
    }

    #[test]
    fn rms_level_of_constant_signal_is_its_magnitude() {
        assert!((rms_level(&[0.5, -0.5, 0.5, -0.5]) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn rms_level_of_sine_wave_is_amplitude_over_sqrt2() {
        let rms = rms_level(&sine_wave(0.8, 1024));
        assert!((rms - 0.8 / std::f32::consts::SQRT_2).abs() < 0.01);
    }

    #[test]
    fn detect_speech_rejects_silence_even_at_zero_threshold() {
        assert!(!detect_speech(&[0.0, 0.0], 0.0));
        assert!(!detect_speech(&[], 0.0));
    }

    #[test]
    fn detect_speech_compares_rms_with_threshold() {
        let loud = sine_wave(0.5, 512);
        let quiet = sine_wave(0.001, 512);
        assert!(detect_speech(&loud, DEFAULT_THRESHOLD_RMS));
        assert!(!detect_speech(&quiet, DEFAULT_THRESHOLD_RMS));
        assert!(!detect_speech(&loud, 0.9));
    }

    #[test]
    fn level_detector_reports_levels_and_speech() {
        let mut detector = LevelDetector::new(DEFAULT_THRESHOLD_RMS);
        let silent = detector.update(&[0.0; 64]);
        assert_eq!(silent.peak, 0.0);
        assert_eq!(silent.rms, 0.0);
        assert!(!silent.speech_active);

        let loud = detector.update(&sine_wave(0.5, 512));
        assert!(loud.peak > 0.49);
        assert!(loud.speech_active);
    }

    #[test]
    fn level_detector_hangover_bridges_short_silences_only() {
        let mut detector = LevelDetector::with_hangover(DEFAULT_THRESHOLD_RMS, 2);
        let silence = [0.0f32; 64];
        assert!(!detector.update(&silence).speech_active);
        assert!(detector.update(&sine_wave(0.5, 512)).speech_active);
        assert!(detector.update(&silence).speech_active);
        assert!(detector.update(&silence).speech_active);
        assert!(!detector.update(&silence).speech_active);
    }

    #[test]
    fn level_detector_reset_clears_hangover() {
        let mut detector = LevelDetector::with_hangover(DEFAULT_THRESHOLD_RMS, 10);
        assert!(detector.update(&sine_wave(0.5, 512)).speech_active);
        detector.reset();
        assert!(!detector.update(&[0.0; 64]).speech_active);
    }

    #[test]
    fn level_detector_default_uses_default_threshold() {
        assert_eq!(
            LevelDetector::default().threshold_rms(),
            DEFAULT_THRESHOLD_RMS
        );
    }

    #[test]
    fn downmix_to_mono_normalizes_i16_and_averages_channels() {
        assert_eq!(downmix_to_mono::<i16>(&[0], 1), vec![0.0]);
        let full_scale = downmix_to_mono::<i16>(&[i16::MAX], 1);
        assert!((full_scale[0] - 1.0).abs() < 0.001);
        let stereo = downmix_to_mono::<i16>(&[16384, -16384, 16384, 16384], 2);
        assert!(stereo[0].abs() < 0.001);
        assert!((stereo[1] - 0.5).abs() < 0.001);
    }

    #[test]
    fn downmix_to_mono_unsigned_silence_is_zero() {
        assert_eq!(downmix_to_mono::<u8>(&[128], 1), vec![0.0]);
        assert_eq!(downmix_to_mono::<u16>(&[32768], 1), vec![0.0]);
    }

    #[test]
    fn downmix_to_mono_passes_f32_through() {
        assert_eq!(downmix_to_mono::<f32>(&[0.25, -0.75], 1), vec![0.25, -0.75]);
        assert_eq!(downmix_to_mono::<f32>(&[1.0, -1.0], 2), vec![0.0]);
    }

    #[test]
    fn downmix_to_mono_handles_empty_and_odd_frames() {
        assert!(downmix_to_mono::<f32>(&[], 2).is_empty());
        assert_eq!(downmix_to_mono::<f32>(&[0.5, 0.5, 0.5], 2), vec![0.5, 0.5]);
        assert_eq!(downmix_to_mono::<f32>(&[0.5], 0), vec![0.5]);
    }

    #[test]
    fn alsa_null_device_is_recognized_as_virtual() {
        assert!(is_alsa_null_device("alsa:null"));
        assert!(!is_alsa_null_device("alsa:default"));
        assert!(!is_alsa_null_device("alsa:hw:CARD=PCH,DEV=0"));
        assert!(!is_alsa_null_device(""));
    }

    #[test]
    fn detecting_devices_never_panics_without_hardware() {
        let _ = list_input_devices();
        let _ = default_input_device();
        let _ = has_microphone();
    }

    #[test]
    fn start_from_unknown_id_is_a_clean_error() {
        assert!(MicrophoneCapture::start_from_id("__no_such_device__").is_err());
    }
}
