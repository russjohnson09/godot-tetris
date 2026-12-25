//! `stylophone_core` — the hardware-independent core of a DIY stylophone.
//!
//! This crate is the first stage of the build described in
//! `docs/STYLOPHONE_CREATION_PLAN.MD` (repository root). It deliberately
//! contains no firmware, GPIO, ADC, or audio-output code — the RP2040 /
//! PIO I2S output path is a later follow-up task — so every piece here is
//! plain `no_std` math plus parsing, and is host-testable with `cargo test`
//! just like `tetris_core` / `klondike_core` elsewhere in this repository.
//!
//! Provided pieces, mirroring the plan's audio path
//! ("oscillator + vibrato + lowpass", 44.1 kHz-oriented synthesis):
//!
//! - [`note`] — note name / MIDI number → frequency (equal temperament,
//!   A4 = 440 Hz), and parsing of the repository's soundboard note-sheet
//!   format (tab-delimited `note<TAB>beats<TAB>lyric` rows) into [`Note`]s.
//! - [`vibrato::Vibrato`] — a switchable triangle-wave LFO whose offset is
//!   expressed in cents, so the firmware can apply the original
//!   instrument's wide, always-on-ish vibrato.
//! - [`glide::Glide`] — exponential-feeling portamento toward a target
//!   pitch (the plan calls for a 10–30 ms glide between notes).
//! - [`lowpass::LowpassFilter`] — a one-pole lowpass whose cutoff can
//!   track the sounding pitch.
//! - [`voice::Voice`] — a square-wave oscillator (the authentic buzzy
//!   stylophone timbre) wired through glide, vibrato, and that lowpass,
//!   producing one `f32` sample at a time for the future firmware to
//!   feed to PIO I2S (or the PWM fallback).
//!
//! # Example
//!
//! ```
//! use stylophone_core::{parse_note_sheet, Voice, VoiceConfig};
//!
//! let notes = parse_note_sheet("A4\t1\nC5\t1\n").unwrap();
//! let mut voice = Voice::new(VoiceConfig::default());
//! voice.note_on(notes[0].frequency_hz);
//! let sample = voice.next_sample();
//! assert!(sample.abs() <= 1.0);
//! ```
//!
//! Only the standard `alloc` crate is used (for the `Vec` returned by
//! note-sheet parsing); there are no external dependencies. The `std`
//! feature is on by default for host builds/tests (the float helpers
//! `powf`/`rem_euclid` are std-only); firmware should depend on this
//! crate with `default-features = false` for a `no_std` build — supplying
//! `powf` for that target (e.g. via `libm`) is part of the firmware task.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod glide;
pub mod lowpass;
pub mod note;
pub mod vibrato;
pub mod voice;

pub use glide::Glide;
pub use lowpass::LowpassFilter;
pub use note::{
    frequency_for_midi, frequency_for_note_name, parse_note_sheet, Note, NoteSheetError,
};
pub use vibrato::Vibrato;
pub use voice::{Voice, VoiceConfig};
