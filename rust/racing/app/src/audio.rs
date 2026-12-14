//! CC0 car audio via rodio: the looped engine recording whose
//! playback rate (pitch and tempo together) rises with the player
//! car's speed, plus one-shot rev/skid/horn clips.
//!
//! The engine clip is Freesound 369054 (`car_idle_ext_loop.wav` by
//! AndrewAlexander, CC0) — see `assets/sounds/SOURCES.MD` for the
//! full attribution record and `docs/PUBLIC_DOMAIN_CAR_SOUNDS.MD` for
//! the pitch-shifting examples this module implements.

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::io::Cursor;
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
}
