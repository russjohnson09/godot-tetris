//! CC0 car audio via rodio: the looped engine recording whose
//! playback rate (pitch and tempo together) rises with the player
//! car's speed, plus one-shot rev/skid/horn clips and synthesized
//! win/lose finish jingles (sine melodies generated in code — no
//! extra audio files needed, see [`Melody`]).
//!
//! The engine clip is Freesound 369054 (`car_idle_ext_loop.wav` by
//! AndrewAlexander, CC0) — see `assets/sounds/SOURCES.MD` for the
//! full attribution record and `docs/PUBLIC_DOMAIN_CAR_SOUNDS.MD` for
//! the pitch-shifting examples this module implements.

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::f64::consts::PI;
use std::io::Cursor;
use std::num::NonZero;
use std::time::{Duration, Instant};

const ENGINE_LOOP: &[u8] = include_bytes!("../assets/sounds/engine_loop.mp3");
const REV: &[u8] = include_bytes!("../assets/sounds/rev.mp3");
const SKID: &[u8] = include_bytes!("../assets/sounds/skid.mp3");
const HORN: &[u8] = include_bytes!("../assets/sounds/horn.mp3");

/// Player-car top speed mirrored from `racing_core` (`MAX_SPEED`, px/s).
const TOP_SPEED: f64 = 300.0;
/// Playback rate at a standstill: the loop was recorded at engine idle.
const IDLE_RATE: f32 = 1.0;
/// Playback rate at top speed.
const MAX_RATE: f32 = 2.5;
/// Lowest playback rate (full reverse), so reverse does not drag.
const MIN_RATE: f32 = 0.75;
/// Speed above which hard braking triggers the skid clip.
const SKID_MIN_SPEED: f64 = 150.0;
/// Minimum gap between skid clips while braking hard.
const SKID_COOLDOWN: Duration = Duration::from_millis(600);

/// Sample rate of the synthesized finish jingles.
const JINGLE_SAMPLE_RATE: u32 = 44_100;
/// Peak amplitude (fraction of full scale) of the jingles.
const JINGLE_VOLUME: f64 = 0.5;

/// Happy finish jingle (player wins): a C major arpeggio rising
/// C–E–G–C. `(frequency Hz, duration s)` per note.
const WIN_JINGLE: [(f64, f64); 4] = [
    (523.25, 0.12),  // C5
    (659.25, 0.12),  // E5
    (783.99, 0.12),  // G5
    (1046.50, 0.36), // C6
];

/// Sad finish jingle (player loses): a descending A–F–D–A line.
/// `(frequency Hz, duration s)` per note.
const LOSE_JINGLE: [(f64, f64); 4] = [
    (440.00, 0.16), // A4
    (349.23, 0.16), // F4
    (293.66, 0.16), // D4
    (220.00, 0.40), // A3
];

/// Playback-rate/pitch factor for the engine loop at `speed` (px/s,
/// negative in reverse): linear from [`IDLE_RATE`] at a standstill to
/// [`MAX_RATE`] at top speed, clamped to [`MIN_RATE`]..=[`MAX_RATE`].
/// Examples: 0 px/s -> 1.00 (idle), 60 -> 1.30, 150 -> 1.75,
/// 300 -> 2.50, -80 (max reverse) -> 0.75.
pub fn engine_rate_for_speed(speed: f64) -> f32 {
    let fraction = (speed / TOP_SPEED).clamp(-1.0, 1.0) as f32;
    (IDLE_RATE + (MAX_RATE - IDLE_RATE) * fraction).clamp(MIN_RATE, MAX_RATE)
}

fn decoder(bytes: &'static [u8]) -> Option<Decoder<Cursor<&'static [u8]>>> {
    Decoder::new(Cursor::new(bytes)).ok()
}

/// A short synthesized melody: sine-wave notes from a static
/// `(frequency Hz, duration s)` table, each with a short fade-in/
/// fade-out envelope so note boundaries don't click. Implements
/// rodio's [`Source`] (mono, [`JINGLE_SAMPLE_RATE`]) so a jingle can
/// be queued on a `Player` like any decoded clip — no audio file
/// needed. Finite: yields exactly the notes' samples, then ends.
struct Melody {
    notes: &'static [(f64, f64)],
    channels: NonZero<u16>,
    sample_rate: NonZero<u32>,
    note_index: usize,
    sample_in_note: usize,
    phase: f64,
    total_samples: usize,
    produced: usize,
}

impl Melody {
    fn new(notes: &'static [(f64, f64)]) -> Self {
        let total_samples = notes
            .iter()
            .map(|(_, secs)| (secs * JINGLE_SAMPLE_RATE as f64).round() as usize)
            .sum();
        Melody {
            notes,
            // Literal non-zero format values (rodio 0.23 uses NonZero types).
            channels: NonZero::new(1).expect("jingle is mono"),
            sample_rate: NonZero::new(JINGLE_SAMPLE_RATE).expect("jingle sample rate is non-zero"),
            note_index: 0,
            sample_in_note: 0,
            phase: 0.0,
            total_samples,
            produced: 0,
        }
    }

    fn samples_in_note(&self, index: usize) -> usize {
        (self.notes[index].1 * self.sample_rate.get() as f64).round() as usize
    }
}

impl Iterator for Melody {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        // Advance past any finished notes.
        while self.note_index < self.notes.len()
            && self.sample_in_note >= self.samples_in_note(self.note_index)
        {
            self.note_index += 1;
            self.sample_in_note = 0;
            self.phase = 0.0;
        }
        if self.note_index >= self.notes.len() {
            return None;
        }
        let freq = self.notes[self.note_index].0;
        let note_len = self.samples_in_note(self.note_index) as f64;
        let pos = self.sample_in_note as f64;
        // Linear fade over the first/last 5% of the note (min 1 sample).
        let fade = (note_len * 0.05).max(1.0);
        let envelope = (pos / fade)
            .min(1.0)
            .min(((note_len - pos) / fade).max(0.0))
            .clamp(0.0, 1.0);
        self.phase += 2.0 * PI * freq / self.sample_rate.get() as f64;
        self.sample_in_note += 1;
        self.produced += 1;
        // rodio 0.23 samples are f32 in [-1.0, 1.0]; the envelope and
        // JINGLE_VOLUME keep the peak at JINGLE_VOLUME.
        Some((envelope * JINGLE_VOLUME * self.phase.sin()) as f32)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.total_samples.saturating_sub(self.produced);
        (remaining, Some(remaining))
    }
}

impl Source for Melody {
    fn current_span_len(&self) -> Option<usize> {
        // One fixed-format span: the whole melody (`Some(0)` once exhausted).
        if self.produced >= self.total_samples {
            Some(0)
        } else {
            Some(self.total_samples)
        }
    }

    fn channels(&self) -> NonZero<u16> {
        self.channels
    }

    fn sample_rate(&self) -> NonZero<u32> {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.total_samples as f64 / self.sample_rate.get() as f64,
        ))
    }
}

/// Owns the audio device and the engine/one-shot players. Dropping it
/// stops all playback.
pub struct CarAudio {
    _sink: MixerDeviceSink,
    engine: Player,
    one_shots: Player,
    last_skid: Option<Instant>,
}

impl CarAudio {
    /// Starts the looping engine clip. Returns `None` when no audio
    /// device is available — the game still runs, just silently.
    pub fn new() -> Option<Self> {
        let sink = DeviceSinkBuilder::open_default_sink().ok()?;
        let engine = Player::connect_new(sink.mixer());
        engine.append(decoder(ENGINE_LOOP)?.repeat_infinite());
        Some(Self {
            one_shots: Player::connect_new(sink.mixer()),
            engine,
            _sink: sink,
            last_skid: None,
        })
    }

    /// Pitch-shifts the engine loop for the current speed.
    pub fn update_engine(&self, speed: f64) {
        self.engine.set_speed(engine_rate_for_speed(speed));
    }

    /// Stops the engine loop: pauses the player so it goes silent
    /// but stays queued to resume. Called when the race finishes, so
    /// the revving engine doesn't drone on over the results.
    pub fn stop_engine(&self) {
        self.engine.pause();
    }

    /// Resumes the engine loop paused by [`CarAudio::stop_engine`]
    /// (called when a new race starts).
    pub fn start_engine(&self) {
        self.engine.play();
    }

    /// Cuts everything sounding on the one-shot player (rev, skid,
    /// horn) and clears its queue.
    pub fn stop_one_shots(&self) {
        self.one_shots.stop();
    }

    /// Ignition/rev one-shot (C key).
    pub fn rev(&self) {
        self.play_one_shot(REV);
    }

    /// Horn one-shot (Space key).
    pub fn horn(&self) {
        self.play_one_shot(HORN);
    }

    /// Skid one-shot when braking hard at speed, with a cooldown so a
    /// held brake does not retrigger it every frame.
    pub fn skid(&mut self, speed: f64, braking: bool) {
        let cooled_down = self
            .last_skid
            .is_none_or(|last| last.elapsed() >= SKID_COOLDOWN);
        if braking && speed.abs() >= SKID_MIN_SPEED && cooled_down {
            self.play_one_shot(SKID);
            self.last_skid = Some(Instant::now());
        }
    }

    /// Happy finish jingle (player wins): the synthesized ascending
    /// [`WIN_JINGLE`] arpeggio on the one-shot player.
    pub fn play_win_jingle(&self) {
        self.one_shots.append(Melody::new(&WIN_JINGLE));
    }

    /// Sad finish jingle (player loses): the synthesized descending
    /// [`LOSE_JINGLE`] phrase on the one-shot player.
    pub fn play_lose_jingle(&self) {
        self.one_shots.append(Melody::new(&LOSE_JINGLE));
    }

    fn play_one_shot(&self, bytes: &'static [u8]) {
        if let Some(source) = decoder(bytes) {
            self.one_shots.append(source);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_rate_matches_pitch_shift_examples() {
        // Standstill = the recording's own idle pitch.
        assert_eq!(engine_rate_for_speed(0.0), IDLE_RATE);
        // Linear climb to top speed.
        assert!((engine_rate_for_speed(60.0) - 1.30).abs() < 1e-6);
        assert!((engine_rate_for_speed(150.0) - 1.75).abs() < 1e-6);
        assert_eq!(engine_rate_for_speed(TOP_SPEED), MAX_RATE);
        // Beyond top speed stays clamped at MAX_RATE.
        assert_eq!(engine_rate_for_speed(10_000.0), MAX_RATE);
        // Max reverse (-80 px/s in racing_core) clamps at MIN_RATE.
        assert_eq!(engine_rate_for_speed(-80.0), MIN_RATE);
    }

    fn expected_samples(notes: &[(f64, f64)]) -> usize {
        notes
            .iter()
            .map(|(_, secs)| (secs * JINGLE_SAMPLE_RATE as f64).round() as usize)
            .sum()
    }

    #[test]
    fn win_jingle_ascends_and_lose_jingle_descends() {
        let win_first = WIN_JINGLE[0].0;
        let win_last = WIN_JINGLE.last().expect("win jingle has notes").0;
        assert!(
            win_last > win_first,
            "win jingle should end higher: {win_first} -> {win_last}"
        );

        let lose_first = LOSE_JINGLE[0].0;
        let lose_last = LOSE_JINGLE.last().expect("lose jingle has notes").0;
        assert!(
            lose_last < lose_first,
            "lose jingle should end lower: {lose_first} -> {lose_last}"
        );
    }

    #[test]
    fn melody_has_expected_length_format_and_samples() {
        let mut win = Melody::new(&WIN_JINGLE);
        assert_eq!(win.channels().get(), 1);
        assert_eq!(win.sample_rate().get(), JINGLE_SAMPLE_RATE);
        let expected = expected_samples(&WIN_JINGLE);
        assert_eq!(
            win.total_duration(),
            Some(Duration::from_secs_f64(
                expected as f64 / JINGLE_SAMPLE_RATE as f64
            ))
        );
        assert_eq!(win.current_span_len(), Some(expected));

        let samples: Vec<f32> = win.by_ref().collect();
        assert_eq!(
            samples.len(),
            expected,
            "melody yields every note's samples"
        );
        assert_eq!(win.next(), None, "melody is exhausted after its notes");
        assert_eq!(win.current_span_len(), Some(0));
        assert!(
            samples.iter().all(|s| s.abs() <= 1.0),
            "f32 samples stay in [-1.0, 1.0]"
        );
        assert!(
            samples.iter().any(|s| s.abs() > 0.01),
            "jingle must be audible, not silent"
        );

        let lose = Melody::new(&LOSE_JINGLE);
        assert_eq!(lose.count(), expected_samples(&LOSE_JINGLE));
    }
}
