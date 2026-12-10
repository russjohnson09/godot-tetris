//! Pitch conversion and note-sheet parsing.
//!
//! Frequencies use equal temperament with A4 = 440 Hz, the same tuning
//! the repository's `soundboard` crate uses. The note-sheet parser accepts
//! exactly the soundboard tab-delimited format (see
//! `rust/soundboard/README.MD`): one note per line as
//! `note<TAB>beats<TAB>lyric`, where a pitch is a letter `A`–`G` with an
//! optional `#`/`b` accidental and an octave number (`C4`, `F#4`, `Bb3`),
//! or `R` / `REST` / `-` for a rest. Comment (`#`) lines, blank lines, and
//! an optional `note/beats/lyric` header row are ignored; everything after
//! the `beats` column is documentation for humans and is ignored.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// A single parsed note: a pitch and a length in beats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// Pitch in Hertz; `0.0` means a rest (silence).
    pub frequency_hz: f32,
    /// Length in quarter-note beats (`1.0` = quarter note, `2.0` = half note).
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

    /// Whether this note is a rest.
    pub const fn is_rest(self) -> bool {
        self.frequency_hz == 0.0
    }
}

/// Errors that can occur when parsing a note sheet.
#[derive(Debug, PartialEq)]
pub enum NoteSheetError {
    /// A single row is malformed. `line` is the 1-based physical line
    /// number, or `0` when the problem is the sheet as a whole (e.g. it
    /// contains no notes).
    Parse { line: usize, message: String },
}

impl fmt::Display for NoteSheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoteSheetError::Parse { line: 0, message } => {
                write!(f, "invalid note sheet: {message}")
            }
            NoteSheetError::Parse { line, message } => {
                write!(f, "invalid note sheet at line {line}: {message}")
            }
        }
    }
}

fn parse_error(line: usize, message: String) -> NoteSheetError {
    NoteSheetError::Parse { line, message }
}

/// Frequency in Hertz for a MIDI note number (69 = A4 = 440 Hz).
pub fn frequency_for_midi(midi: i32) -> f32 {
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

/// Whether a note-sheet pitch field names a rest (`R`, `REST`, or `-`).
pub fn is_rest_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("R") || name.eq_ignore_ascii_case("REST") || name == "-"
}

/// MIDI note number for a pitch name such as `C4`, `F#4`, or `Bb3`.
///
/// # Errors
///
/// Returns `Err` for a rest name or if the name is not a letter `A`–`G`
/// with an optional `#`/`b` accidental and a valid octave number.
pub fn midi_for_note_name(name: &str) -> Result<i32, &'static str> {
    if is_rest_name(name) {
        return Err("a rest has no pitch");
    }
    let semitone = letter_semitone(name)?;
    parse_pitch_suffix(name, semitone)
}

fn letter_semitone(name: &str) -> Result<i32, &'static str> {
    let letter = name
        .chars()
        .next()
        .map(|c| c.to_ascii_uppercase())
        .ok_or("note name is empty")?;
    match letter {
        'C' => Ok(0),
        'D' => Ok(2),
        'E' => Ok(4),
        'F' => Ok(5),
        'G' => Ok(7),
        'A' => Ok(9),
        'B' => Ok(11),
        _ => Err("unknown note letter (expected `A` to `G`)"),
    }
}

fn parse_pitch_suffix(name: &str, semitone: i32) -> Result<i32, &'static str> {
    let rest = &name[1..];
    let (accidental, octave_field) = match rest.strip_prefix('#') {
        Some(after_sharp) => (1, after_sharp),
        None => match rest.strip_prefix('b') {
            Some(after_flat) => (-1, after_flat),
            None => (0, rest),
        },
    };
    let octave: i32 = octave_field
        .parse()
        .map_err(|_| "note name is missing a valid octave number")?;
    Ok((octave + 1) * 12 + semitone + accidental)
}

/// Frequency in Hertz for a pitch name such as `C4`, `F#4`, or `Bb3`, or
/// `0.0` for a rest (`R` / `REST` / `-`).
///
/// # Errors
///
/// Returns `Err` if the name is neither a rest nor a valid pitch name;
/// see [`midi_for_note_name`].
pub fn frequency_for_note_name(name: &str) -> Result<f32, &'static str> {
    if is_rest_name(name) {
        return Ok(0.0);
    }
    Ok(frequency_for_midi(midi_for_note_name(name)?))
}

/// Parses a soundboard-format note sheet into notes.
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
/// # Errors
///
/// Returns [`NoteSheetError::Parse`] with the offending line number for an
/// unknown pitch, a missing/invalid/non-positive `beats` value, or a
/// sheet containing no notes.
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
        if notes.is_empty() && note_field.eq_ignore_ascii_case("note") {
            continue;
        }
        notes.push(parse_row(line_number, line, note_field, &mut fields)?);
    }
    if notes.is_empty() {
        return Err(parse_error(0, String::from("note sheet contains no notes")));
    }
    Ok(notes)
}

fn parse_row(
    line_number: usize,
    line: &str,
    note_field: &str,
    fields: &mut core::str::Split<'_, char>,
) -> Result<Note, NoteSheetError> {
    let beats_field = fields.next().map(str::trim).ok_or_else(|| {
        parse_error(
            line_number,
            alloc::format!("expected tab-separated `note` and `beats` columns, got `{line}`"),
        )
    })?;
    let frequency_hz = frequency_for_note_name(note_field).map_err(|message| {
        parse_error(line_number, alloc::format!("{message} in `{note_field}`"))
    })?;
    let beats = parse_beats(line_number, beats_field)?;
    Ok(Note::new(frequency_hz, beats))
}

fn parse_beats(line_number: usize, beats_field: &str) -> Result<f32, NoteSheetError> {
    let beats: f32 = beats_field.parse().map_err(|_| {
        parse_error(
            line_number,
            alloc::format!("`beats` must be a number, got `{beats_field}`"),
        )
    })?;
    if !beats.is_finite() || beats <= 0.0 {
        return Err(parse_error(
            line_number,
            alloc::format!("`beats` must be positive, got `{beats_field}`"),
        ));
    }
    Ok(beats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() < 0.01
    }

    #[test]
    fn midi_numbers_map_to_equal_temperament_frequencies() {
        assert!(close(frequency_for_midi(69), 440.0)); // A4
        assert!(close(frequency_for_midi(60), 261.63)); // C4
        assert!(close(frequency_for_midi(81), 880.0)); // A5, one octave up
        assert!(close(frequency_for_midi(57), 220.0)); // A3, one octave down
    }

    #[test]
    fn pitch_names_map_to_frequencies_and_rests_to_zero() {
        assert!(close(frequency_for_note_name("A4").unwrap(), 440.0));
        assert!(close(frequency_for_note_name("C4").unwrap(), 261.63));
        assert!(close(frequency_for_note_name("F#4").unwrap(), 369.99));
        assert!(close(frequency_for_note_name("Bb3").unwrap(), 233.08));
        assert!(close(frequency_for_note_name("c5").unwrap(), 523.25));
        assert_eq!(frequency_for_note_name("R").unwrap(), 0.0);
        assert_eq!(frequency_for_note_name("REST").unwrap(), 0.0);
        assert_eq!(frequency_for_note_name("-").unwrap(), 0.0);
        assert!(frequency_for_note_name("H4").is_err());
        assert!(frequency_for_note_name("C").is_err());
        assert!(frequency_for_note_name("C#").is_err());
    }

    #[test]
    fn enharmonic_spellings_agree() {
        assert!(close(
            frequency_for_note_name("C#4").unwrap(),
            frequency_for_note_name("Db4").unwrap()
        ));
    }

    #[test]
    fn parse_handles_comments_header_pitches_and_rests() {
        let sheet = "# comment\n\nnote\tbeats\tlyric\nC4\t1\tfirst\nF#4\t0.5\nBb3\t2\nR\t1\ta rest\n c5 \t 1 \textra\tcolumns\n";
        let notes = parse_note_sheet(sheet).unwrap();
        assert_eq!(notes.len(), 5);
        assert!(close(notes[0].frequency_hz, 261.63));
        assert_eq!(notes[0].beats, 1.0);
        assert!(close(notes[1].frequency_hz, 369.99));
        assert_eq!(notes[1].beats, 0.5);
        assert!(close(notes[2].frequency_hz, 233.08));
        assert!(notes[3].is_rest());
        assert!(close(notes[4].frequency_hz, 523.25));
    }

    #[test]
    fn parse_accepts_crlf_and_sheets_without_a_header() {
        let notes = parse_note_sheet("C4\t1\r\nG4\t2\r\n").unwrap();
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[1].beats, 2.0);
    }

    #[test]
    fn parse_reports_bad_rows_with_line_numbers() {
        for (sheet, line) in [
            ("H4\t1\n", 1),
            ("C4\n", 1),
            ("C4\tone\n", 1),
            ("C4\t0\n", 1),
            ("C4\t-1\n", 1),
            ("C\t1\n", 1),
            ("# c\n\nC4\t1\nX9\t1\n", 4),
        ] {
            match parse_note_sheet(sheet) {
                Err(NoteSheetError::Parse { line: actual, .. }) => {
                    assert_eq!(actual, line, "{sheet:?}")
                }
                other => panic!("expected parse error for {sheet:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn parse_rejects_empty_sheets() {
        for sheet in ["", "note\tbeats\n", "# only a comment\n"] {
            assert!(matches!(
                parse_note_sheet(sheet),
                Err(NoteSheetError::Parse { line: 0, .. })
            ));
        }
    }

    #[test]
    fn parse_reads_a_real_soundboard_sheet_unchanged() {
        // The plan requires reusing the soundboard note-sheet format, so
        // its shipped Twinkle sheet must parse here as-is: 42 notes, 48
        // beats, opening and closing on C4.
        let sheet = include_str!("../../../soundboard/notes/twinkle_twinkle.tsv");
        let notes = parse_note_sheet(sheet).unwrap();
        assert_eq!(notes.len(), 42);
        assert_eq!(notes.iter().map(|note| note.beats).sum::<f32>(), 48.0);
        assert!(close(notes[0].frequency_hz, 261.63));
        assert!(close(notes[41].frequency_hz, 261.63));
    }
}
