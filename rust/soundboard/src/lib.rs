//! `soundboard` — a small, sharable sound library.
//!
//! It synthesizes simple melodies in memory as 16-bit PCM WAV data and can
//! play them back through the default audio output device (via the `rodio`
//! crate). Melodies are stored as human-readable, tab-delimited note sheets
//! (see [`parse_note_sheet`] for the format) rather than hard-coded in Rust:
//! the built-in tunes ship as `notes/twinkle_twinkle.tsv` ("Twinkle Twinkle
//! Little Star"), `notes/all_star_opening.tsv` (the opening phrase of
//! "All Star" by Smash Mouth), `notes/mary_had_a_little_lamb.tsv` ("Mary Had
//! a Little Lamb"), `notes/ode_to_joy.tsv` (Beethoven's "Ode to Joy"),
//! `notes/freak_on_a_leash.tsv` ("Freak on a Leash" by Korn), and
//! `notes/funkytown.tsv` (the synth riff from "Funkytown" by Lipps Inc.),
//! embedded in the binary with `include_str!` and parsed into [`Note`]s on
//! demand. Edit those `.tsv` files to change a tune — no Rust changes needed
//! — or load your own sheet from disk with [`load_note_sheet`]. A seventh
//! sheet, `notes/you_win_jingle.tsv`, is an original short, gentle C-major
//! jingle for celebrating a win: it rises to C5, then steps back down and
//! resolves onto a held C5. It is synthesized more quietly, with warmer
//! harmonics and gentler fades than the other tunes (see
//! [`YOU_WIN_JINGLE_AMPLITUDE`] and [`you_win_jingle`][you_win_jingle]).
//!
//! The crate is built as both a shared library (`cdylib`) and a normal Rust
//! library (`rlib`), so it can be linked from other Rust projects in this
//! workspace or loaded by non-Rust tools.
//!
//! # Example
//!
//! ```no_run
//! use soundboard::Soundboard;
//!
//! if let Ok(board) = Soundboard::new() {
//!     let _ = board.play_twinkle_twinkle();
//! }
//! ```
//!
//! Without any audio hardware involved, the tunes can also be obtained as
//! raw WAV bytes via [`twinkle_twinkle_wav`] and [`all_star_opening_wav`],
//! and arbitrary note sheets can be parsed with [`parse_note_sheet`] or
//! [`load_note_sheet`] and synthesized with [`synthesize_melody`].
//!
//! # Invariant: embedded sheets must parse
//!
//! The seven built-in tune accessors (`twinkle_twinkle`, `all_star_opening`,
//! etc.) use `.expect()` on `parse_note_sheet` results. This is a documented
//! invariant: the embedded `.tsv` files ship with the binary and the test
//! suite verifies they parse. If parsing fails, it's a programmer error
//! (corrupt embedded data), not a runtime condition. See
//! docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD Tier A guidelines.
#![allow(clippy::expect_used)]

use rodio::decoder::DecoderError;
use rodio::{Decoder, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink};
use std::fmt;
use std::io::Cursor;
use std::path::Path;

/// Sample rate (Hz) of synthesized audio.
pub const SAMPLE_RATE: u32 = 44_100;

/// Default duration of one beat (a quarter note) in seconds.
pub const DEFAULT_BEAT_SECONDS: f32 = 0.5;

// Note frequencies in equal temperament (A4 = 440 Hz), octave 4. These are
// a convenience for building melodies in code; note sheets name pitches
// directly (e.g. `F#4`) and the parser computes frequencies itself.
pub const C4: f32 = 261.63;
pub const D4: f32 = 293.66;
pub const E4: f32 = 329.63;
pub const F4: f32 = 349.23;
pub const G4: f32 = 392.00;
pub const A4: f32 = 440.00;
pub const B4: f32 = 493.88;

/// A single musical note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// Pitch of the note in Hertz. `0.0` is a rest (silence) — this is what
    /// a `R` row in a note sheet parses to.
    pub frequency_hz: f32,
    /// Length of the note in beats (1.0 = one quarter note, 2.0 = one half note).
    pub beats: f32,
}

impl Note {
    /// Creates a note with the given frequency (Hz) and length (in beats).
    pub const fn new(frequency_hz: f32, beats: f32) -> Self {
        Note {
            frequency_hz,
            beats,
        }
    }
}

/// Errors that can occur when reading or parsing a note sheet.
#[derive(Debug)]
pub enum NoteSheetError {
    /// The note sheet file could not be read.
    Io(std::io::Error),
    /// A line of the note sheet is not a valid note row. `line` is the
    /// 1-based physical line number, or `0` when the problem is the sheet
    /// as a whole (e.g. it contains no notes).
    Parse {
        /// 1-based line number of the offending row, or 0 for whole-sheet errors.
        line: usize,
        /// Human-readable description of what is wrong with the row.
        message: String,
    },
}

impl fmt::Display for NoteSheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoteSheetError::Io(e) => write!(f, "could not read note sheet: {e}"),
            NoteSheetError::Parse { line: 0, message } => {
                write!(f, "invalid note sheet: {message}")
            }
            NoteSheetError::Parse { line, message } => {
                write!(f, "invalid note sheet at line {line}: {message}")
            }
        }
    }
}

impl std::error::Error for NoteSheetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            NoteSheetError::Io(e) => Some(e),
            NoteSheetError::Parse { .. } => None,
        }
    }
}

impl From<std::io::Error> for NoteSheetError {
    fn from(error: std::io::Error) -> Self {
        NoteSheetError::Io(error)
    }
}

fn parse_error(line: usize, message: impl Into<String>) -> NoteSheetError {
    NoteSheetError::Parse {
        line,
        message: message.into(),
    }
}

/// Built-in note sheet for "Twinkle Twinkle Little Star" (C major), embedded
/// from `notes/twinkle_twinkle.tsv`. Each line of the song is 8 beats long;
/// the last note of every line is a half note (2 beats). The full melody is
/// 42 notes / 48 beats. Edit the `.tsv` file to change the tune.
pub const TWINKLE_TWINKLE_SHEET: &str = include_str!("../notes/twinkle_twinkle.tsv");

/// Built-in note sheet for the opening phrase of "All Star" by Smash Mouth
/// (1999), embedded from `notes/all_star_opening.tsv`. The original is in
/// F# major; this arrangement is transposed to C major. Only the opening
/// vocal phrase ("Somebody once told me the world is gonna roll me / I
/// ain't the sharpest tool in the shed") is included — 23 pitched notes
/// plus a half-beat breath rest / 14.5 beats, not the full song. The
/// melody is the one sung on those words (jump up to G4 on "-bod-", step
/// down through E4/D4 to C4, rise to F4 on "world", and slide down
/// A3–G3 on "shed"); it was transcribed from the Hooktheory TheoryTab
/// analysis of the song and cross-checked against a lyric-aligned vocal
/// line tab (see the header comments in the `.tsv` file for links). Edit
/// the `.tsv` file to change it.
pub const ALL_STAR_OPENING_SHEET: &str = include_str!("../notes/all_star_opening.tsv");

/// Built-in note sheet for "Mary Had a Little Lamb" (C major), embedded
/// from `notes/mary_had_a_little_lamb.tsv`.
pub const MARY_HAD_A_LITTLE_LAMB_SHEET: &str = include_str!("../notes/mary_had_a_little_lamb.tsv");

/// Built-in note sheet for Beethoven's "Ode to Joy" (C major), embedded
/// from `notes/ode_to_joy.tsv`.
pub const ODE_TO_JOY_SHEET: &str = include_str!("../notes/ode_to_joy.tsv");

/// Built-in note sheet for "Freak on a Leash" by Korn (C major), embedded
/// from `notes/freak_on_a_leash.tsv`. The syncopated scat breakdown
/// ("Boom na da no din na na") opens on a tight 0.25-beat rhythm, followed by
/// the chorus runs ("Something takes a part of me / I guess I was just meant
/// to be / All this taking a part of me / Guess I'm just messed up") over
/// 36 beats (46 rows including rests). Edit the `.tsv` file to change it.
pub const FREAK_ON_A_LEASH_SHEET: &str = include_str!("../notes/freak_on_a_leash.tsv");

/// Built-in note sheet for the synth riff from "Funkytown" by Lipps Inc.
/// (1980), embedded from `notes/funkytown.tsv`. The original is in C minor;
/// this is a simplified single-line arrangement of the riff that opens the
/// song: a fast stutter up from G4 to a peak on Eb5 (0.25-beat stutters make
/// it recognizable), a stepwise descent, then an answering phrase settling on
/// the tonic C4 (20 pitched notes plus a half-beat breath rest / 11.25
/// beats). Edit the `.tsv` file to change it.
pub const FUNKYTOWN_SHEET: &str = include_str!("../notes/funkytown.tsv");

/// Built-in note sheet for an original short "you win" jingle, embedded
/// from `notes/you_win_jingle.tsv`: a gentle C-major phrase (a G4 pickup
/// rising to C5, through E5 to a brief G5 crest, stepping back down to D5,
/// a breath rest, then a held C5) of 9 rows including the rest / 6 beats.
/// Edit the `.tsv` file to change it.
pub const YOU_WIN_JINGLE_SHEET: &str = include_str!("../notes/you_win_jingle.tsv");

/// Peak amplitude used for [`you_win_jingle_wav`] (and therefore
/// [`Soundboard::play_you_win_jingle`]).
///
/// The other tunes are synthesized by [`synthesize_melody`] at a peak
/// amplitude of 0.8; the win jingle is deliberately much quieter (0.30,
/// roughly 8.5 dB below that) so it celebrates without blaring, and its
/// notes use warmer harmonics and gentler fades (see
/// [`synthesize_melody_soft`]).
pub const YOU_WIN_JINGLE_AMPLITUDE: f32 = 0.30;

/// Parses a tab-delimited note sheet into notes.
///
/// Format (one note per line, fields separated by tabs):
///
/// ```text
/// # comment lines and blank lines are ignored
/// note<TAB>beats<TAB>lyric          <- optional header row, ignored
/// C4<TAB>1<TAB>Twinkle, twinkle...  <- lyric column is documentation only
/// R<TAB>0.5                         <- `R` (or `REST` / `-`) is a rest
/// ```
///
/// The `lyric` column and any further columns are ignored, so sheets stay
/// readable for humans. A pitch is a letter `A`–`G` (case-insensitive), an
/// optional `#` or `b` accidental, and an octave number — e.g. `C4`, `F#4`,
/// `Bb3`, `C5`. Frequencies use equal temperament with A4 = 440 Hz. `beats`
/// is the length in quarter notes (`1`, `0.5`, `2`, ...) and must be a
/// positive number. Windows (CRLF) line endings are accepted.
///
/// # Errors
///
/// Returns [`NoteSheetError::Parse`] with the offending line number for an
/// unknown pitch, a missing/invalid/non-positive `beats` value, or a sheet
/// containing no notes.
pub fn parse_note_sheet(text: &str) -> Result<Vec<Note>, NoteSheetError> {
    let mut notes = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let note_field = fields.next().unwrap_or_default().trim();
        // Optional header row (`note beats lyric ...`) before the first note.
        if notes.is_empty() && note_field.eq_ignore_ascii_case("note") {
            continue;
        }
        let beats_field = fields.next().map(str::trim).ok_or_else(|| {
            parse_error(
                line_number,
                format!("expected tab-separated `note` and `beats` columns, got `{line}`"),
            )
        })?;
        let frequency_hz = frequency_for_note_name(note_field)
            .map_err(|message| parse_error(line_number, message))?;
        let beats: f32 = beats_field.parse().map_err(|_| {
            parse_error(
                line_number,
                format!("`beats` must be a number, got `{beats_field}`"),
            )
        })?;
        if !beats.is_finite() || beats <= 0.0 {
            return Err(parse_error(
                line_number,
                format!("`beats` must be positive, got `{beats_field}`"),
            ));
        }
        notes.push(Note::new(frequency_hz, beats));
    }
    if notes.is_empty() {
        return Err(parse_error(0, "note sheet contains no notes"));
    }
    Ok(notes)
}

/// Loads and parses a note sheet from a file (see [`parse_note_sheet`] for
/// the format).
///
/// # Errors
///
/// Returns [`NoteSheetError::Io`] if the file cannot be read, or
/// [`NoteSheetError::Parse`] if its contents are not a valid note sheet.
pub fn load_note_sheet(path: impl AsRef<Path>) -> Result<Vec<Note>, NoteSheetError> {
    let text = std::fs::read_to_string(path)?;
    parse_note_sheet(&text)
}

/// Frequency in Hertz for a pitch name such as `C4`, `F#4` or `Bb3`, or
/// `0.0` for a rest (`R` / `REST` / `-`). Equal temperament, A4 = 440 Hz:
/// MIDI note numbers map to frequency as `440 * 2^((midi - 69) / 12)`.
fn frequency_for_note_name(name: &str) -> Result<f32, String> {
    if name.eq_ignore_ascii_case("R") || name.eq_ignore_ascii_case("REST") || name == "-" {
        return Ok(0.0);
    }
    let mut chars = name.chars();
    let letter = chars
        .next()
        .map(|c| c.to_ascii_uppercase())
        .filter(|c| ('A'..='G').contains(c))
        .ok_or_else(|| {
            format!("unknown note `{name}` (expected a pitch like `C4`/`F#4`, or `R` for a rest)")
        })?;
    let semitone = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        _ => 11, // 'B'
    };
    let rest = chars.as_str();
    let (accidental, octave_field) = match rest.strip_prefix('#') {
        Some(after_sharp) => (1, after_sharp),
        None => match rest.strip_prefix('b') {
            Some(after_flat) => (-1, after_flat),
            None => (0, rest),
        },
    };
    let octave: i32 = octave_field
        .parse()
        .map_err(|_| format!("note `{name}` is missing a valid octave number"))?;
    let midi = (octave + 1) * 12 + semitone + accidental;
    Ok(440.0 * 2f32.powf((midi - 69) as f32 / 12.0))
}

/// "Twinkle Twinkle Little Star" from the embedded
/// [`TWINKLE_TWINKLE_SHEET`].
///
/// # Panics
///
/// Panics if the embedded sheet fails to parse. That cannot happen unless
/// the shipped `.tsv` is edited into an invalid state; the test suite
/// parses both embedded sheets to guard against that.
pub fn twinkle_twinkle() -> Vec<Note> {
    parse_note_sheet(TWINKLE_TWINKLE_SHEET)
        .expect("embedded notes/twinkle_twinkle.tsv must be a valid note sheet")
}

/// Opening phrase of "All Star" by Smash Mouth from the embedded
/// [`ALL_STAR_OPENING_SHEET`].
///
/// # Panics
///
/// Panics if the embedded sheet fails to parse; see [`twinkle_twinkle`].
pub fn all_star_opening() -> Vec<Note> {
    parse_note_sheet(ALL_STAR_OPENING_SHEET)
        .expect("embedded notes/all_star_opening.tsv must be a valid note sheet")
}

/// "Mary Had a Little Lamb" from the embedded
/// [`MARY_HAD_A_LITTLE_LAMB_SHEET`].
///
/// # Panics
///
/// Panics if the embedded sheet fails to parse.
pub fn mary_had_a_little_lamb() -> Vec<Note> {
    parse_note_sheet(MARY_HAD_A_LITTLE_LAMB_SHEET)
        .expect("embedded notes/mary_had_a_little_lamb.tsv must be a valid note sheet")
}

/// Beethoven's "Ode to Joy" from the embedded
/// [`ODE_TO_JOY_SHEET`].
///
/// # Panics
///
/// Panics if the embedded sheet fails to parse.
pub fn ode_to_joy() -> Vec<Note> {
    parse_note_sheet(ODE_TO_JOY_SHEET)
        .expect("embedded notes/ode_to_joy.tsv must be a valid note sheet")
}

/// "Freak on a Leash" from the embedded
/// [`FREAK_ON_A_LEASH_SHEET`].
///
/// # Panics
///
/// Panics if the embedded sheet fails to parse.
pub fn freak_on_a_leash() -> Vec<Note> {
    parse_note_sheet(FREAK_ON_A_LEASH_SHEET)
        .expect("embedded notes/freak_on_a_leash.tsv must be a valid note sheet")
}

/// Synth riff from "Funkytown" from the embedded [`FUNKYTOWN_SHEET`].
///
/// # Panics
///
/// Panics if the embedded sheet fails to parse.
pub fn funkytown() -> Vec<Note> {
    parse_note_sheet(FUNKYTOWN_SHEET)
        .expect("embedded notes/funkytown.tsv must be a valid note sheet")
}

/// Original short "you win" jingle from the embedded
/// [`YOU_WIN_JINGLE_SHEET`].
///
/// # Panics
///
/// Panics if the embedded sheet fails to parse.
pub fn you_win_jingle() -> Vec<Note> {
    parse_note_sheet(YOU_WIN_JINGLE_SHEET)
        .expect("embedded notes/you_win_jingle.tsv must be a valid note sheet")
}

/// Total length of a melody in seconds, at the given seconds-per-beat tempo.
pub fn melody_duration_seconds(notes: &[Note], beat_seconds: f32) -> f32 {
    notes.iter().map(|note| note.beats).sum::<f32>() * beat_seconds
}

/// Settings for [`synthesize_melody_with_settings`]: how a melody is turned
/// into samples.
#[derive(Clone, Copy)]
struct SynthSettings {
    /// Peak amplitude as a fraction of `i16::MAX` (0.0–1.0).
    amplitude: f32,
    /// Relative harmonic weights: `harmonics[0]` is the fundamental,
    /// `harmonics[1]` the second harmonic, and so on. They are normalized
    /// by their sum, so their overall level stays within `amplitude`.
    harmonics: &'static [f32],
    /// Fade-in / fade-out lengths in seconds before clamping to a fraction
    /// of each note's duration.
    attack_seconds: f32,
    release_seconds: f32,
    /// Exponential decay rate per second applied within each note
    /// (`0.0` = sustained at full level, like [`synthesize_melody`]).
    decay_per_second: f32,
    /// Use smoothstep (S-curve) fades instead of linear ramps.
    smooth_envelope: bool,
}

/// Synthesizes a melody as 16-bit PCM mono WAV bytes (44-byte RIFF header).
///
/// Each note is a sine wave with a short attack/release envelope so note
/// transitions don't click. `beat_seconds` is the tempo: the duration of one
/// beat (quarter note) in seconds. Notes are rendered at a peak amplitude of
/// 0.8 (see [`synthesize_melody_soft`] for a quieter, softer rendering).
pub fn synthesize_melody(notes: &[Note], beat_seconds: f32) -> Vec<u8> {
    synthesize_melody_with_settings(
        notes,
        beat_seconds,
        SynthSettings {
            amplitude: 0.8,
            harmonics: &[1.0],
            attack_seconds: 0.01,
            release_seconds: 0.05,
            decay_per_second: 0.0,
            smooth_envelope: false,
        },
    )
}

/// Like [`synthesize_melody`], but softer and at a caller-chosen peak
/// amplitude (clamped to 0.0–1.0): notes blend in quiet second/third
/// harmonics for a warmer timbre, fade in/out along smoothstep curves over
/// longer attack/release times, and decay gently within each note instead
/// of sustaining at full volume. Short celebration sounds such as the
/// "you win" jingle use this so they don't sound like a PC speaker beep.
///
/// `amplitude` is a fraction of full scale: 0.30 is roughly 8.5 dB quieter
/// than [`synthesize_melody`]'s 0.8.
pub fn synthesize_melody_soft(notes: &[Note], beat_seconds: f32, amplitude: f32) -> Vec<u8> {
    synthesize_melody_with_settings(
        notes,
        beat_seconds,
        SynthSettings {
            amplitude: amplitude.clamp(0.0, 1.0),
            harmonics: &[1.0, 0.35, 0.12],
            attack_seconds: 0.04,
            release_seconds: 0.15,
            decay_per_second: 0.6,
            smooth_envelope: true,
        },
    )
}

fn synthesize_melody_with_settings(
    notes: &[Note],
    beat_seconds: f32,
    settings: SynthSettings,
) -> Vec<u8> {
    let sample_rate = SAMPLE_RATE;
    let total_samples: usize = notes
        .iter()
        .map(|note| (note.beats * beat_seconds * sample_rate as f32).round() as usize)
        .sum();
    let data_size = (total_samples * 2) as u32;

    let mut wav = Vec::with_capacity(44 + data_size as usize);
    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_size).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    // fmt chunk: PCM, mono, 16-bit
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // audio format: PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // channels: mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
                                                 // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());

    // Normalize the harmonics by their sum so the waveform's peak can never
    // exceed the requested amplitude no matter how many partials are added.
    let harmonic_sum: f32 = settings.harmonics.iter().sum();

    for note in notes {
        let duration = note.beats * beat_seconds;
        let num_samples = (duration * sample_rate as f32).round() as usize;
        if num_samples == 0 {
            continue;
        }
        // Short fades at both ends of each note avoid audible clicks.
        // Clamp relative to the note length so very short notes can't invert.
        let attack = settings.attack_seconds.min(duration * 0.25);
        let release = settings.release_seconds.min(duration * 0.25);

        for i in 0..num_samples {
            let t = i as f32 / sample_rate as f32;
            let fade = if t < attack {
                t / attack
            } else if t > duration - release {
                (duration - t) / release
            } else {
                1.0
            };
            // Optionally soften the fade corners from linear ramps into
            // smoothstep S-curves, and let the note decay gently within
            // its own length (decay_per_second = 0 keeps the level up).
            let envelope = if settings.smooth_envelope {
                fade * fade * (3.0 - 2.0 * fade)
            } else {
                fade
            } * (-settings.decay_per_second * t).exp();
            let phase = 2.0 * std::f32::consts::PI * note.frequency_hz * t;
            let wave: f32 = settings
                .harmonics
                .iter()
                .enumerate()
                .map(|(index, weight)| weight * ((index as f32 + 1.0) * phase).sin())
                .sum::<f32>()
                / harmonic_sum;
            let sample = (settings.amplitude * i16::MAX as f32 * wave * envelope) as i16;
            wav.extend_from_slice(&sample.to_le_bytes());
        }
    }

    wav
}

/// "Twinkle Twinkle Little Star" (from [`TWINKLE_TWINKLE_SHEET`])
/// synthesized at the default tempo.
pub fn twinkle_twinkle_wav() -> Vec<u8> {
    synthesize_melody(&twinkle_twinkle(), DEFAULT_BEAT_SECONDS)
}

/// Opening phrase of "All Star" by Smash Mouth (see
/// [`ALL_STAR_OPENING_SHEET`]) synthesized at the default tempo.
pub fn all_star_opening_wav() -> Vec<u8> {
    synthesize_melody(&all_star_opening(), DEFAULT_BEAT_SECONDS)
}

/// "Mary Had a Little Lamb" (from [`MARY_HAD_A_LITTLE_LAMB_SHEET`])
/// synthesized at the default tempo.
pub fn mary_had_a_little_lamb_wav() -> Vec<u8> {
    synthesize_melody(&mary_had_a_little_lamb(), DEFAULT_BEAT_SECONDS)
}

/// Beethoven's "Ode to Joy" (from [`ODE_TO_JOY_SHEET`])
/// synthesized at the default tempo.
pub fn ode_to_joy_wav() -> Vec<u8> {
    synthesize_melody(&ode_to_joy(), DEFAULT_BEAT_SECONDS)
}

/// "Freak on a Leash" (from [`FREAK_ON_A_LEASH_SHEET`])
/// synthesized at the default tempo.
pub fn freak_on_a_leash_wav() -> Vec<u8> {
    synthesize_melody(&freak_on_a_leash(), DEFAULT_BEAT_SECONDS)
}

/// Synth riff from "Funkytown" (from [`FUNKYTOWN_SHEET`])
/// synthesized at the default tempo.
pub fn funkytown_wav() -> Vec<u8> {
    synthesize_melody(&funkytown(), DEFAULT_BEAT_SECONDS)
}

/// Original short "you win" jingle (from [`YOU_WIN_JINGLE_SHEET`])
/// synthesized at the default tempo.
///
/// Deliberately softer than the other tunes: rendered with
/// [`synthesize_melody_soft`] at [`YOU_WIN_JINGLE_AMPLITUDE`] instead of
/// [`synthesize_melody`]'s plain-sine 0.8 peak, so it comes out quieter and
/// rounder rather than like a loud PC-speaker beep.
pub fn you_win_jingle_wav() -> Vec<u8> {
    synthesize_melody_soft(
        &you_win_jingle(),
        DEFAULT_BEAT_SECONDS,
        YOU_WIN_JINGLE_AMPLITUDE,
    )
}

/// Errors that can occur when opening the audio device or decoding a sound.
#[derive(Debug)]
pub enum SoundboardError {
    /// The default audio output device could not be opened.
    NoAudioDevice(DeviceSinkError),
    /// Synthesized (or supplied) WAV data could not be decoded for playback.
    Decode(DecoderError),
}

impl fmt::Display for SoundboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SoundboardError::NoAudioDevice(e) => write!(f, "no audio output device: {e}"),
            SoundboardError::Decode(e) => write!(f, "could not decode sound: {e}"),
        }
    }
}

impl std::error::Error for SoundboardError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SoundboardError::NoAudioDevice(e) => Some(e),
            SoundboardError::Decode(e) => Some(e),
        }
    }
}

impl From<DeviceSinkError> for SoundboardError {
    fn from(error: DeviceSinkError) -> Self {
        SoundboardError::NoAudioDevice(error)
    }
}

impl From<DecoderError> for SoundboardError {
    fn from(error: DecoderError) -> Self {
        SoundboardError::Decode(error)
    }
}

/// Plays sounds through the default audio output device.
///
/// Keep the `Soundboard` alive while a sound is playing; dropping it closes
/// the audio stream.
pub struct Soundboard {
    sink: MixerDeviceSink,
}

impl Soundboard {
    /// Opens the default audio output device.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::NoAudioDevice`] if no output device is
    /// available or the stream cannot be started.
    pub fn new() -> Result<Self, SoundboardError> {
        Ok(Soundboard {
            sink: DeviceSinkBuilder::open_default_sink()?,
        })
    }

    /// Plays WAV bytes (16-bit PCM, as produced by [`synthesize_melody`]).
    ///
    /// Playback is asynchronous: this returns as soon as the sound has been
    /// queued on the mixer.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the bytes are not a decodable
    /// audio stream.
    pub fn play_wav(&self, wav_bytes: &[u8]) -> Result<(), SoundboardError> {
        let source = Decoder::new(Cursor::new(wav_bytes.to_vec()))?;
        self.sink.mixer().add(source);
        Ok(())
    }

    /// Plays "Twinkle Twinkle Little Star" at the default tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded (not expected in practice, since the bytes are generated here).
    pub fn play_twinkle_twinkle(&self) -> Result<(), SoundboardError> {
        self.play_wav(&twinkle_twinkle_wav())
    }

    /// Plays the opening phrase of "All Star" by Smash Mouth at the default
    /// tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded (not expected in practice, since the bytes are generated here).
    pub fn play_all_star(&self) -> Result<(), SoundboardError> {
        self.play_wav(&all_star_opening_wav())
    }

    /// Plays "Mary Had a Little Lamb" at the default tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded.
    pub fn play_mary_had_a_little_lamb(&self) -> Result<(), SoundboardError> {
        self.play_wav(&mary_had_a_little_lamb_wav())
    }

    /// Plays Beethoven's "Ode to Joy" at the default tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded.
    pub fn play_ode_to_joy(&self) -> Result<(), SoundboardError> {
        self.play_wav(&ode_to_joy_wav())
    }

    /// Plays "Freak on a Leash" at the default tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded.
    pub fn play_freak_on_a_leash(&self) -> Result<(), SoundboardError> {
        self.play_wav(&freak_on_a_leash_wav())
    }

    /// Plays the synth riff from "Funkytown" at the default tempo.
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized tune cannot be
    /// decoded.
    pub fn play_funkytown(&self) -> Result<(), SoundboardError> {
        self.play_wav(&funkytown_wav())
    }

    /// Plays the original short "you win" jingle at the default tempo, at
    /// the reduced [`YOU_WIN_JINGLE_AMPLITUDE`] with the softer timbre of
    /// [`you_win_jingle_wav`].
    ///
    /// # Errors
    ///
    /// Returns [`SoundboardError::Decode`] if the synthesized jingle cannot be
    /// decoded.
    pub fn play_you_win_jingle(&self) -> Result<(), SoundboardError> {
        self.play_wav(&you_win_jingle_wav())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::Source;

    fn assert_note(note: &Note, expected_frequency_hz: f32, expected_beats: f32) {
        // Parsed frequencies are computed by formula, so they differ from the
        // rounded C4..B4 constants by a few thousandths of a Hertz.
        assert!(
            (note.frequency_hz - expected_frequency_hz).abs() < 0.01,
            "frequency was {}, expected {expected_frequency_hz}",
            note.frequency_hz
        );
        assert_eq!(note.beats, expected_beats);
    }

    #[test]
    fn melody_has_expected_notes() {
        let melody = twinkle_twinkle();
        assert_eq!(melody.len(), 42);
        // Opens and closes on C4; each line ends on a half note.
        assert_note(&melody[0], C4, 1.0);
        assert_note(&melody[6], G4, 2.0);
        assert_note(&melody[13], C4, 2.0);
        assert_note(&melody[41], C4, 2.0);
    }

    #[test]
    fn melody_is_48_beats_long() {
        let melody = twinkle_twinkle();
        let total_beats: f32 = melody.iter().map(|n| n.beats).sum();
        assert_eq!(total_beats, 48.0);
        assert_eq!(melody_duration_seconds(&melody, DEFAULT_BEAT_SECONDS), 24.0);
    }

    #[test]
    fn wav_header_is_valid_and_sized_correctly() {
        let wav = twinkle_twinkle_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");

        let riff_size = u32::from_le_bytes(wav[4..8].try_into().unwrap());
        assert_eq!(riff_size as usize, wav.len() - 8);

        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(data_size, wav.len() - 44);

        // 16-bit mono samples at SAMPLE_RATE for the full 24 s melody.
        let expected_samples = (48.0 * DEFAULT_BEAT_SECONDS * SAMPLE_RATE as f32) as usize;
        assert_eq!(data_size, expected_samples * 2);
    }

    #[test]
    fn synthesized_audio_is_not_silent() {
        let wav = twinkle_twinkle_wav();
        let mut peak: i32 = 0;
        for chunk in wav[44..].as_chunks::<2>().0 {
            let sample = i16::from_le_bytes(*chunk) as i32;
            peak = peak.max(sample.abs());
        }
        // The loudest sample should be well above silence (envelope peak).
        assert!(
            peak > 10_000,
            "peak sample was {peak}, expected audible audio"
        );
    }

    #[test]
    fn synthesized_wav_decodes_with_rodio() {
        // Decoding in memory (no audio hardware needed) proves the WAV bytes
        // are well-formed for the same decoder used during playback.
        let wav = twinkle_twinkle_wav();
        let decoder = Decoder::new(Cursor::new(wav)).unwrap();
        assert_eq!(decoder.channels().get(), 1);
    }

    #[test]
    fn all_star_opening_has_expected_notes() {
        let melody = all_star_opening();
        // 23 pitched notes (one per sung syllable, with "shed" sung on
        // two notes) plus the half-beat breath rest between the lines.
        assert_eq!(melody.len(), 24);
        // "Somebody once told me…" opens on C4, jumps up to G4 on
        // "-bod-", and peaks on F4 on "world"; the half-beat rest at
        // index 13 is the breath before "I ain't…".
        assert_note(&melody[0], C4, 1.0);
        assert_note(&melody[1], G4, 0.5);
        assert_note(&melody[7], F4, 1.0);
        assert_note(&melody[13], 0.0, 0.5);
        // The phrase ends sliding down A3–G3 on "she-d".
        assert_note(&melody[22], 220.0, 1.0); // A3
        assert_note(&melody[23], 196.0, 1.0); // G3
    }

    #[test]
    fn all_star_opening_is_14_and_a_half_beats_long() {
        let melody = all_star_opening();
        let total_beats: f32 = melody.iter().map(|n| n.beats).sum();
        assert_eq!(total_beats, 14.5);
        assert_eq!(melody_duration_seconds(&melody, DEFAULT_BEAT_SECONDS), 7.25);
    }

    #[test]
    fn all_star_wav_header_and_audio() {
        let wav = all_star_opening_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");

        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(data_size, wav.len() - 44);

        // 16-bit mono samples at SAMPLE_RATE for the full 7.25 s phrase.
        let expected_samples = (14.5 * DEFAULT_BEAT_SECONDS * SAMPLE_RATE as f32) as usize;
        assert_eq!(data_size, expected_samples * 2);

        let mut peak: i32 = 0;
        for chunk in wav[44..].as_chunks::<2>().0 {
            let sample = i16::from_le_bytes(*chunk) as i32;
            peak = peak.max(sample.abs());
        }
        assert!(
            peak > 10_000,
            "peak sample was {peak}, expected audible audio"
        );

        let decoder = Decoder::new(Cursor::new(wav)).unwrap();
        assert_eq!(decoder.channels().get(), 1);
    }

    #[test]
    fn funkytown_has_expected_notes() {
        let melody = funkytown();
        // Fast three-note G4 stutter, up through C5 to the Eb5 peak, stepwise
        // descent down to G4, breath rest, then the answering phrase down to C4.
        assert_eq!(melody.len(), 21);
        // Opens with the fast G4 stutter, peaks on Eb5 at index 6.
        assert_note(&melody[0], G4, 0.25);
        assert_note(&melody[2], G4, 0.25);
        assert_note(&melody[4], 466.16, 0.25); // Bb4
        assert_note(&melody[6], 622.25, 1.0); // Eb5
                                              // The half-beat breath rest follows the descent to G4.
        assert_note(&melody[12], 0.0, 0.5);
        // The riff settles on the tonic C4.
        assert_note(&melody[20], C4, 1.5);
    }

    #[test]
    fn funkytown_is_11_and_a_quarter_beats_long() {
        let melody = funkytown();
        let total_beats: f32 = melody.iter().map(|n| n.beats).sum();
        assert_eq!(total_beats, 11.25);
        assert_eq!(
            melody_duration_seconds(&melody, DEFAULT_BEAT_SECONDS),
            5.625
        );
    }

    #[test]
    fn funkytown_wav_header_and_audio() {
        let wav = funkytown_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");

        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(data_size, wav.len() - 44);

        // 16-bit mono samples at SAMPLE_RATE for the full 5.625 s riff.
        // Expected size mirrors the synth's per-note rounding (0.25-beat
        // notes round 5512.5 samples up to 5513, a few samples of drift).
        let expected_samples: usize = funkytown()
            .iter()
            .map(|n| (n.beats * DEFAULT_BEAT_SECONDS * SAMPLE_RATE as f32).round() as usize)
            .sum();
        assert_eq!(data_size, expected_samples * 2);

        let mut peak: i32 = 0;
        for chunk in wav[44..].as_chunks::<2>().0 {
            let sample = i16::from_le_bytes(*chunk) as i32;
            peak = peak.max(sample.abs());
        }
        assert!(
            peak > 10_000,
            "peak sample was {peak}, expected audible audio"
        );

        let decoder = Decoder::new(Cursor::new(wav)).unwrap();
        assert_eq!(decoder.channels().get(), 1);
    }

    #[test]
    fn you_win_jingle_has_expected_notes() {
        let melody = you_win_jingle();
        // A G4 pickup rises to C5 and the brief G5 crest, steps back down
        // G5-F5-E5-D5, breathes, then resolves onto a held C5 — no octave
        // climb to a shrill held C6.
        assert_eq!(melody.len(), 9);
        assert_note(&melody[0], G4, 0.5);
        assert_note(&melody[1], 523.25, 0.5); // C5
        assert_note(&melody[2], 659.26, 0.5); // E5
        assert_note(&melody[3], 783.99, 0.5); // G5
        assert_note(&melody[4], 698.46, 0.5); // F5
        assert_note(&melody[5], 659.26, 0.5); // E5
        assert_note(&melody[6], 587.33, 0.5); // D5
        assert_note(&melody[7], 0.0, 0.5); // breath rest
        assert_note(&melody[8], 523.25, 2.0); // C5, held to finish
    }

    #[test]
    fn you_win_jingle_is_6_beats_long() {
        let melody = you_win_jingle();
        let total_beats: f32 = melody.iter().map(|n| n.beats).sum();
        assert_eq!(total_beats, 6.0);
        assert_eq!(melody_duration_seconds(&melody, DEFAULT_BEAT_SECONDS), 3.0);
    }

    #[test]
    fn you_win_jingle_wav_header_and_audio() {
        let wav = you_win_jingle_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(data_size, wav.len() - 44);
        let expected_samples: usize = you_win_jingle()
            .iter()
            .map(|n| (n.beats * DEFAULT_BEAT_SECONDS * SAMPLE_RATE as f32).round() as usize)
            .sum();
        assert_eq!(data_size, expected_samples * 2);
        let mut peak: i32 = 0;
        for chunk in wav[44..].as_chunks::<2>().0 {
            let sample = i16::from_le_bytes(*chunk) as i32;
            peak = peak.max(sample.abs());
        }
        // Audible, but deliberately quiet: the soft rendering peaks far
        // below the other tunes' 0.8-amplitude peaks (which exceed 10,000).
        assert!(
            (4_000..12_000).contains(&peak),
            "peak sample was {peak}, expected a quiet but audible jingle"
        );
        let decoder = Decoder::new(Cursor::new(wav)).unwrap();
        assert_eq!(decoder.channels().get(), 1);
    }

    #[test]
    fn you_win_jingle_is_quieter_than_default_synthesis() {
        // The same notes through the plain 0.8-amplitude sine synthesis
        // must come out well over twice as loud (peak-wise) as the soft
        // win-jingle rendering.
        let peak_of = |wav: &[u8]| -> i32 {
            wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|chunk| i16::from_le_bytes(*chunk) as i32)
                .map(i32::abs)
                .max()
                .unwrap_or(0)
        };
        let soft_peak = peak_of(&you_win_jingle_wav());
        let default_peak = peak_of(&synthesize_melody(&you_win_jingle(), DEFAULT_BEAT_SECONDS));
        assert!(
            soft_peak * 2 < default_peak,
            "soft peak {soft_peak}, default peak {default_peak}"
        );
        // Amplitude is clamped: 0.0 renders silence, >1.0 renders as 1.0.
        let silent = synthesize_melody_soft(&you_win_jingle(), DEFAULT_BEAT_SECONDS, 0.0);
        assert_eq!(peak_of(&silent), 0);
        assert_eq!(
            synthesize_melody_soft(&you_win_jingle(), DEFAULT_BEAT_SECONDS, 2.0),
            synthesize_melody_soft(&you_win_jingle(), DEFAULT_BEAT_SECONDS, 1.0)
        );
    }

    #[test]
    fn embedded_sheets_parse() {
        // Guards the shipped .tsv files (and the `expect` in the accessors):
        // editing notes/*.tsv into an invalid state fails here.
        assert_eq!(
            parse_note_sheet(TWINKLE_TWINKLE_SHEET).unwrap(),
            twinkle_twinkle()
        );
        assert_eq!(
            parse_note_sheet(ALL_STAR_OPENING_SHEET).unwrap(),
            all_star_opening()
        );
        assert_eq!(
            parse_note_sheet(MARY_HAD_A_LITTLE_LAMB_SHEET).unwrap(),
            mary_had_a_little_lamb()
        );
        assert_eq!(parse_note_sheet(ODE_TO_JOY_SHEET).unwrap(), ode_to_joy());
        assert_eq!(
            parse_note_sheet(FREAK_ON_A_LEASH_SHEET).unwrap(),
            freak_on_a_leash()
        );
        assert_eq!(parse_note_sheet(FUNKYTOWN_SHEET).unwrap(), funkytown());
        assert_eq!(
            parse_note_sheet(YOU_WIN_JINGLE_SHEET).unwrap(),
            you_win_jingle()
        );
    }

    #[test]
    fn load_note_sheet_reads_embedded_tsv_from_disk() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/notes/twinkle_twinkle.tsv");
        assert_eq!(load_note_sheet(path).unwrap(), twinkle_twinkle());
        let freak_path = concat!(env!("CARGO_MANIFEST_DIR"), "/notes/freak_on_a_leash.tsv");
        assert_eq!(load_note_sheet(freak_path).unwrap(), freak_on_a_leash());
        let win_path = concat!(env!("CARGO_MANIFEST_DIR"), "/notes/you_win_jingle.tsv");
        assert_eq!(load_note_sheet(win_path).unwrap(), you_win_jingle());
    }

    #[test]
    fn freak_on_a_leash_has_expected_notes_and_rhythm() {
        let melody = freak_on_a_leash();
        // syncopated scat opens on E4 with 0.25-beat "na da" fragments,
        // the chorus runs to the D4 "me" (index 22), then three more long
        // chorus phrases finish on D4 "up".
        // Beats: scat 3.5 + 3.5, then 8.0 + 0.5 rest, 7.5 + 0.5 rest,
        // 6.0 + 0.5 rest, 6.0 = 36.0 total (46 rows including rests).
        assert_eq!(melody.len(), 46);
        // Scat opens Boom-na-da-no-din-na with a fast 0.25-beat syncopation.
        assert_note(&melody[0], E4, 0.5);
        assert_note(&melody[1], E4, 0.25);
        assert_note(&melody[2], 293.66, 0.25); // D4
        assert_note(&melody[3], C4, 0.5);
        // Chorus "Something takes a part of me" runs from index 16.
        assert_note(&melody[16], C4, 1.0);
        assert_note(&melody[22], 293.66, 2.0); // D4 "me"
                                               // Final syllable lands on D4 for half note.
        assert_note(&melody[45], 293.66, 2.0); // D4 "up"
        let total_beats: f32 = melody.iter().map(|n| n.beats).sum();
        assert_eq!(total_beats, 36.0);
    }

    #[test]
    fn freak_on_a_leash_wav_header_and_audio() {
        let wav = freak_on_a_leash_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[36..40], b"data");
        let data_size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        // Per-note rounding (0.25-beat scat fragments) adds a few samples.
        let expected_samples: usize = freak_on_a_leash()
            .iter()
            .map(|n| (n.beats * DEFAULT_BEAT_SECONDS * SAMPLE_RATE as f32).round() as usize)
            .sum();
        assert_eq!(data_size, expected_samples * 2);
        let decoder = Decoder::new(Cursor::new(wav)).unwrap();
        assert_eq!(decoder.channels().get(), 1);
    }

    #[test]
    fn load_note_sheet_missing_file_is_io_error() {
        let result = load_note_sheet("notes/does-not-exist.tsv");
        assert!(matches!(result, Err(NoteSheetError::Io(_))), "{result:?}");
    }

    #[test]
    fn parse_note_sheet_handles_pitches_rests_and_lyrics() {
        let sheet = "# comment\n\nnote\tbeats\tlyric\nC4\t1\tfirst\nF#4\t0.5\nBb3\t2\nR\t1\ta-rest\n c5 \t 1 \textra\tcolumns\n";
        let notes = parse_note_sheet(sheet).unwrap();
        assert_eq!(notes.len(), 5);
        assert_note(&notes[0], 261.63, 1.0); // C4
        assert_note(&notes[1], 369.99, 0.5); // F#4
        assert_note(&notes[2], 233.08, 2.0); // Bb3
        assert_note(&notes[3], 0.0, 1.0); // R rest
        assert_note(&notes[4], 523.25, 1.0); // lowercase c5, padded fields
    }

    #[test]
    fn parse_note_sheet_accepts_crlf_and_no_header() {
        let notes = parse_note_sheet("C4\t1\r\nG4\t2\r\n").unwrap();
        assert_eq!(notes.len(), 2);
        assert_note(&notes[1], G4, 2.0);
    }

    #[test]
    fn parse_note_sheet_reports_bad_rows_with_line_numbers() {
        for (sheet, line) in [
            ("H4\t1\n", 1),               // unknown pitch
            ("C4\n", 1),                  // missing beats column
            ("C4\tone\n", 1),             // non-numeric beats
            ("C4\t0\n", 1),               // zero beats
            ("C4\t-1\n", 1),              // negative beats
            ("C\t1\n", 1),                // missing octave
            ("# c\n\nC4\t1\nX9\t1\n", 4), // bad row after good rows
        ] {
            match parse_note_sheet(sheet) {
                Err(NoteSheetError::Parse {
                    line: actual,
                    message,
                }) => assert_eq!(actual, line, "{sheet:?} ({message})"),
                other => panic!("expected parse error for {sheet:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn parse_note_sheet_rejects_empty_sheets() {
        for sheet in ["", "note\tbeats\n", "# only a comment\n"] {
            assert!(matches!(
                parse_note_sheet(sheet),
                Err(NoteSheetError::Parse { line: 0, .. })
            ));
        }
    }
}
