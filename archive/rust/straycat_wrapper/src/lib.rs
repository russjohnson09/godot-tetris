//! `straycat_wrapper` — an example wrapper around
//! [straycat-rs](https://github.com/UtaUtaUtau/straycat-rs), a Rust
//! WORLD-based UTAU singing resampler (MIT).
//!
//! straycat-rs is an *executable* resampler, not a library crate: like
//! every UTAU resampler it is invoked once per note (see its
//! `src/parser.rs` upstream, https://github.com/UtaUtaUtau/straycat-rs):
//!
//! ```text
//! straycat-rs <in.wav> <out.wav> <pitch> <velocity> <flags> <offset>
//!             <length> <consonant> <cutoff> <volume> <modulation>
//!             <tempo> <pitchbend>
//! ```
//!
//! This crate wraps that process so a whole song renders with one call:
//! it parses a note sheet (pitch / duration / voicebank-alias lyric per
//! note, the same TSV shape as `rust/soundboard/notes/`), looks each lyric
//! up in a
//! voicebank's `oto.ini`, runs straycat-rs once per note, and stitches
//! the renders (trimmed/padded to their exact durations, rests as
//! silence) into one 16-bit mono WAV.
//!
//! A voicebank is **not** bundled: UTAU voicebanks are tens to hundreds
//! of MB and usually forbid redistribution (see
//! `docs/UTAU_RUST_SINGING_SYNTHESIS.MD`). Pass a voicebank folder
//! containing `oto.ini` whose aliases match the song sheet's lyrics
//! (the built-in sheet uses the English diphones of
//! `masato_genki_retake/oto.ini`).
//!
//! # Example
//!
//! ```no_run
//! use straycat_wrapper::{render_song, StraycatResampler, Voicebank};
//! use std::path::Path;
//!
//! if let (Ok(bank), Ok(resampler), Ok(song)) = (
//!     Voicebank::load(Path::new("my_voicebank")),
//!     StraycatResampler::find(),
//!     straycat_wrapper::mary_had_a_little_lamb(),
//! ) {
//!     if let Ok(rendered) = render_song(&song, &bank, &resampler, &Default::default()) {
//!         let _ = straycat_wrapper::write_wav(Path::new("mary.wav"), &rendered);
//!     }
//! }
//! ```

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Default tempo (quarter-note beats per minute) for rendered songs.
pub const DEFAULT_TEMPO_BPM: f64 = 120.0;
/// Default duration of one beat (a quarter note) in seconds.
pub const DEFAULT_BEAT_SECONDS: f64 = 0.5;
/// Sample rate assumed when a song renders no pitched notes (all rests).
pub const DEFAULT_SAMPLE_RATE: u32 = 44_100;

/// Errors from parsing sheets/banks and rendering songs.
#[derive(Debug)]
pub enum WrapperError {
    /// Reading/writing a file failed.
    Io(std::io::Error),
    /// A note sheet or `oto.ini` could not be parsed. `line` is 1-based,
    /// or 0 when the problem is the file/sheet as a whole.
    Parse {
        /// Which file was being parsed (`"note sheet"` or `"oto.ini"`).
        file: &'static str,
        /// 1-based line number, or 0 for whole-file problems.
        line: usize,
        /// Human-readable description of the problem.
        message: String,
    },
    /// The voicebank could not serve a note (no `oto.ini`, unknown lyric,
    /// sample file missing, ...).
    Voicebank(String),
    /// The straycat-rs executable could not be found, could not be run,
    /// or exited with failure.
    Resampler(String),
    /// A WAV (voicebank sample or render) was not 16-bit mono PCM, or
    /// renders disagreed on sample rate.
    Wav(String),
}

impl fmt::Display for WrapperError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WrapperError::Io(e) => write!(f, "I/O error: {e}"),
            WrapperError::Parse {
                file,
                line: 0,
                message,
            } => write!(f, "invalid {file}: {message}"),
            WrapperError::Parse {
                file,
                line,
                message,
            } => {
                write!(f, "invalid {file} at line {line}: {message}")
            }
            WrapperError::Voicebank(m) => write!(f, "voicebank error: {m}"),
            WrapperError::Resampler(m) => write!(f, "straycat-rs error: {m}"),
            WrapperError::Wav(m) => write!(f, "WAV error: {m}"),
        }
    }
}

impl std::error::Error for WrapperError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WrapperError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for WrapperError {
    fn from(e: std::io::Error) -> Self {
        WrapperError::Io(e)
    }
}

fn parse_error(file: &'static str, line: usize, message: impl Into<String>) -> WrapperError {
    WrapperError::Parse {
        file,
        line,
        message: message.into(),
    }
}

/// A single note in a song.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// MIDI pitch (C4 = 60), or `None` for a rest.
    pub midi: Option<i32>,
    /// Length in beats (1.0 = one quarter note).
    pub beats: f64,
    /// Voicebank alias for this note (e.g. the English diphone `"m eh"`,
    /// or a CV syllable such as `"ma"` in a Japanese bank);
    /// empty/ignored for rests.
    pub lyric: String,
}

/// Converts a pitch name such as `"C4"`, `"F#4"` or `"Bb3"` to a MIDI
/// note number (C4 = 60).
///
/// # Errors
///
/// Returns `Err` for anything that is not `<letter>[#|b]<octave>`, or
/// whose MIDI number falls outside `0..=127`.
pub fn note_name_to_midi(name: &str) -> Result<i32, String> {
    let name = name.trim();
    let invalid = || format!("invalid pitch {name:?}: expected e.g. C4, F#4 or Bb3");
    let mut chars = name.chars();
    let letter = chars.next().ok_or_else(invalid)?;
    let base = match letter.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return Err(invalid()),
    };
    let rest = chars.as_str();
    let (semitone, rest) = match rest.strip_prefix('#') {
        Some(r) => (1, r),
        None => match rest.strip_prefix('b') {
            Some(r) => (-1, r),
            None => (0, rest),
        },
    };
    let octave: i32 = rest.parse().map_err(|_| invalid())?;
    let midi = (octave + 1) * 12 + base + semitone;
    if !(0..=127).contains(&midi) {
        return Err(format!("pitch {name:?} is MIDI {midi}, outside 0..=127"));
    }
    Ok(midi)
}

/// Converts a MIDI note number to a sharp pitch name (`60 -> "C4"`).
pub fn midi_to_note_name(midi: i32) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[midi.rem_euclid(12) as usize],
        midi.div_euclid(12) - 1
    )
}

/// Parses a tab-delimited note sheet: one `note <TAB> beats <TAB> lyric`
/// row per note, `#` comments and blank lines ignored, an optional
/// header row (`note beats lyric`) skipped. `R` is a rest; any other
/// sung note must name a lyric (the voicebank alias to sing).
///
/// # Errors
///
/// Returns [`WrapperError::Parse`] (with the 1-based line number) for
/// malformed rows, and for a sheet containing no notes.
pub fn parse_note_sheet(text: &str) -> Result<Vec<Note>, WrapperError> {
    let mut notes = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').map(str::trim).collect();
        if fields[0].eq_ignore_ascii_case("note") {
            continue; // header row
        }
        notes.push(parse_note_row(&fields, line_no)?);
    }
    if notes.is_empty() {
        return Err(parse_error("note sheet", 0, "sheet contains no notes"));
    }
    Ok(notes)
}

fn parse_note_row(fields: &[&str], line_no: usize) -> Result<Note, WrapperError> {
    let err = |m: String| parse_error("note sheet", line_no, m);
    if fields.len() < 2 {
        return Err(err(format!(
            "expected `note<TAB>beats<TAB>lyric`, got {} field(s)",
            fields.len()
        )));
    }
    let midi = if fields[0].eq_ignore_ascii_case("R") {
        None
    } else {
        Some(note_name_to_midi(fields[0]).map_err(err)?)
    };
    let beats: f64 = fields[1]
        .parse()
        .map_err(|_| err(format!("invalid beat count {:?}", fields[1])))?;
    if beats <= 0.0 {
        return Err(err(format!("beat count must be positive, got {beats}")));
    }
    let lyric = fields.get(2).copied().unwrap_or("").to_string();
    if midi.is_some() && lyric.is_empty() {
        return Err(err(format!(
            "pitched note {:?} has no lyric (voicebank alias)",
            fields[0]
        )));
    }
    Ok(Note { midi, beats, lyric })
}

/// One `oto.ini` entry: which sample WAV holds a lyric, and the timing
/// regions (milliseconds) passed through to the resampler.
#[derive(Clone, Debug, PartialEq)]
pub struct OtoEntry {
    /// Sample WAV file name, relative to the voicebank folder.
    pub file: String,
    /// `offset` — where the usable region starts in the sample.
    pub offset_ms: f64,
    /// `consonant` — stretch point (end of the consonant part).
    pub consonant_ms: f64,
    /// `cutoff` — where the usable region ends (negative = ms before
    /// the sample end, per oto.ini convention).
    pub cutoff_ms: f64,
}

/// Parses `oto.ini` text into alias → [`OtoEntry`]. Lines look like
/// `file.wav=alias,offset,consonant,cutoff,preutterance,overlap`;
/// missing trailing numbers default to 0, a trailing `?` on an alias
/// (UTAU's "hidden alias" marker) is stripped, and `;`/`#` comment
/// lines are ignored. Lines with an empty alias field are also
/// skipped: some distributed banks contain them (sample regions with
/// no usable alias — e.g. the Rizumu Teion CV folder), and since they
/// can never be looked up they should not fail the whole bank.
/// Preutterance/overlap are parsed positionally but not stored: this
/// wrapper concatenates notes back-to-back (see `render_song`), so it
/// has no use for them.
///
/// # Errors
///
/// Returns [`WrapperError::Parse`] with the 1-based line number for
/// malformed lines.
pub fn parse_oto_ini(text: &str) -> Result<HashMap<String, OtoEntry>, WrapperError> {
    let mut entries = HashMap::new();
    for (idx, raw) in text.lines().enumerate() {
        if let Some((alias, entry)) = parse_oto_line(raw, idx + 1)? {
            entries.insert(alias, entry);
        }
    }
    Ok(entries)
}

fn parse_oto_line(raw: &str, line_no: usize) -> Result<Option<(String, OtoEntry)>, WrapperError> {
    let line = raw.trim();
    if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
        return Ok(None);
    }
    let err = |m: String| parse_error("oto.ini", line_no, m);
    let (file, rest) = line
        .split_once('=')
        .ok_or_else(|| err(format!("expected `file.wav=alias,...`, got {line:?}")))?;
    let mut fields = rest.split(',');
    let alias = clean_alias(fields.next().unwrap_or(""));
    if alias.is_empty() {
        // Unusable entry (see parse_oto_ini docs): skip like a comment.
        return Ok(None);
    }
    let offset_ms = oto_number(fields.next(), line_no, "offset")?;
    let consonant_ms = oto_number(fields.next(), line_no, "consonant")?;
    let cutoff_ms = oto_number(fields.next(), line_no, "cutoff")?;
    Ok(Some((
        alias,
        OtoEntry {
            file: clean_file(file),
            offset_ms,
            consonant_ms,
            cutoff_ms,
        },
    )))
}

fn clean_alias(alias: &str) -> String {
    let a = alias.trim().trim_matches('"');
    a.strip_suffix('?').unwrap_or(a).trim().to_string()
}

fn clean_file(file: &str) -> String {
    file.trim().trim_matches('"').to_string()
}

fn oto_number(field: Option<&str>, line_no: usize, what: &str) -> Result<f64, WrapperError> {
    match field.map(str::trim) {
        None | Some("") => Ok(0.0),
        Some(s) => s
            .parse()
            .map_err(|_| parse_error("oto.ini", line_no, format!("invalid {what} value {s:?}"))),
    }
}

/// A loaded UTAU voicebank: a folder containing `oto.ini` and the
/// sample WAVs it references.
#[derive(Debug)]
pub struct Voicebank {
    dir: PathBuf,
    entries: HashMap<String, OtoEntry>,
}

/// Collects `oto.ini` paths under `dir`: `dir`'s own first, then
/// subfolders in sorted order (recursively). Used by
/// [`Voicebank::load`] to merge split-folder banks the way UTAU does.
fn collect_oto_inis(dir: &Path, out: &mut Vec<PathBuf>) {
    let own = dir.join("oto.ini");
    if own.is_file() {
        out.push(own);
    }
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    let mut subdirs: Vec<PathBuf> = read_dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    subdirs.sort_unstable();
    for sub in subdirs {
        collect_oto_inis(&sub, out);
    }
}

impl Voicebank {
    /// Loads the voicebank in `dir` by parsing its `oto.ini`.
    ///
    /// Like UTAU itself, `oto.ini` files in subfolders are merged in:
    /// some banks split their samples across subfolders (e.g. the
    /// bundled Rizumu Teion English VCCV keeps sonorant CVs in `CV/`,
    /// obstruent CVs in `CV_CVC/`, and pure vowels in `V/`). The root
    /// `oto.ini` is read first, then subfolders in sorted order, and
    /// each subfolder entry's sample path is rewritten relative to
    /// `dir`; on duplicate aliases the first entry wins. Flat banks
    /// (a single `oto.ini`, no subfolders) load exactly as before.
    ///
    /// oto.ini files in Japanese voicebanks are often Shift-JIS rather
    /// than UTF-8; that is tolerated (lossy decoding) because CV
    /// aliases and file names are normally ASCII.
    ///
    /// # Errors
    ///
    /// Returns [`WrapperError::Voicebank`] if no `oto.ini` exists in
    /// `dir` or its subfolders, [`WrapperError::Parse`] if one is
    /// malformed.
    pub fn load(dir: &Path) -> Result<Voicebank, WrapperError> {
        let mut oto_paths = Vec::new();
        collect_oto_inis(dir, &mut oto_paths);
        if oto_paths.is_empty() {
            return Err(WrapperError::Voicebank(format!(
                "no oto.ini in {} (is that a voicebank folder?)",
                dir.display()
            )));
        }
        let mut entries = HashMap::new();
        for oto_path in oto_paths {
            let bytes = std::fs::read(&oto_path)?;
            let text = String::from_utf8_lossy(&bytes);
            let parsed = parse_oto_ini(&text)?;
            // Sample paths in a subfolder oto.ini are relative to that
            // subfolder; rewrite them relative to dir so rendering can
            // simply join them onto dir (see render_song).
            let parent = oto_path.parent().unwrap_or(dir);
            let rel = parent.strip_prefix(dir).unwrap_or(Path::new(""));
            for (alias, mut entry) in parsed {
                if !rel.as_os_str().is_empty() {
                    entry.file = PathBuf::from(rel)
                        .join(&entry.file)
                        .to_string_lossy()
                        .into_owned();
                }
                entries.entry(alias).or_insert(entry);
            }
        }
        Ok(Voicebank {
            dir: dir.to_path_buf(),
            entries,
        })
    }

    /// The voicebank folder this bank was loaded from.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The `oto.ini` entry for `alias`, if the bank has one. Aliases
    /// are matched exactly against the sheet's lyric strings (e.g. the
    /// built-in sheet uses English diphones such as `"m eh"`; a Japanese
    /// CV sheet would use lowercase romaji such as `"ma"`).
    pub fn entry(&self, alias: &str) -> Option<&OtoEntry> {
        self.entries.get(alias)
    }

    /// Short human-readable summary of known aliases, for error hints.
    fn alias_summary(&self) -> String {
        let mut aliases: Vec<&str> = self.entries.keys().map(String::as_str).collect();
        aliases.sort_unstable();
        match aliases.len() {
            0 => "none".to_string(),
            n if n <= 8 => aliases.join(", "),
            n => format!("{n} aliases, first few: {}", aliases[..8].join(", ")),
        }
    }
}

/// Parameters for one straycat-rs invocation — the fields of its
/// `ResamplerArgs` (upstream `src/parser.rs`), in command-line order.
#[derive(Clone, Debug, PartialEq)]
pub struct ResampleParams {
    /// Target pitch as a MIDI number (or note name; straycat-rs accepts both).
    pub pitch_midi: i32,
    /// `velocity` — sample stretch; 100 = as recorded.
    pub velocity: f64,
    /// Resampler `flags` string (e.g. `"B30g-40"`); see straycat-rs's
    /// `flag_docs.md` upstream. Empty = defaults.
    pub flags: String,
    /// `offset` — oto offset, ms.
    pub offset_ms: f64,
    /// `length` — requested render length, ms.
    pub length_ms: f64,
    /// `consonant` — oto consonant point, ms.
    pub consonant_ms: f64,
    /// `cutoff` — oto cutoff, ms (negative = before sample end).
    pub cutoff_ms: f64,
    /// `volume` — 100 = unchanged.
    pub volume: f64,
    /// `modulation` — vibrato amount; 0 = none.
    pub modulation: f64,
    /// `tempo` in BPM; passed to straycat-rs as `!<bpm>`.
    pub tempo_bpm: f64,
    /// `pitchbend` — base64 pitch curve; `"AA"` is flat.
    pub pitchbend: String,
}

impl Default for ResampleParams {
    fn default() -> Self {
        ResampleParams {
            pitch_midi: 60,
            velocity: 100.0,
            flags: String::new(),
            offset_ms: 0.0,
            length_ms: 1000.0,
            consonant_ms: 0.0,
            cutoff_ms: 0.0,
            volume: 100.0,
            modulation: 0.0,
            tempo_bpm: DEFAULT_TEMPO_BPM,
            pitchbend: "AA".to_string(),
        }
    }
}

/// Builds the straycat-rs argument vector for one note, in the order
/// its `ResamplerArgs` declares. Pure (no I/O) so it can be unit-tested.
fn straycat_args(input: &Path, output: &Path, p: &ResampleParams) -> Vec<String> {
    vec![
        input.to_string_lossy().into_owned(),
        output.to_string_lossy().into_owned(),
        p.pitch_midi.to_string(),
        p.velocity.to_string(),
        p.flags.clone(),
        p.offset_ms.to_string(),
        p.length_ms.to_string(),
        p.consonant_ms.to_string(),
        p.cutoff_ms.to_string(),
        p.volume.to_string(),
        p.modulation.to_string(),
        format!("!{}", p.tempo_bpm),
        p.pitchbend.clone(),
    ]
}

/// Anything that can pitch-shift one sample WAV to one note. The real
/// implementation spawns straycat-rs; tests substitute a fake.
pub trait Resampler {
    /// Renders `input_wav` at the requested pitch/length into `output_wav`.
    fn render(
        &self,
        input_wav: &Path,
        output_wav: &Path,
        params: &ResampleParams,
    ) -> Result<(), WrapperError>;
}

/// A [`Resampler`] backed by the straycat-rs executable.
#[derive(Clone, Debug)]
pub struct StraycatResampler {
    exe: PathBuf,
}

impl StraycatResampler {
    /// Wraps a specific straycat-rs executable path.
    pub fn new(exe: impl Into<PathBuf>) -> Self {
        StraycatResampler { exe: exe.into() }
    }

    /// The wrapped executable path.
    pub fn exe(&self) -> &Path {
        &self.exe
    }

    /// Finds straycat-rs on `PATH` (`straycat-rs` or `straycat-rs.exe`).
    ///
    /// # Errors
    ///
    /// Returns [`WrapperError::Resampler`] if neither name is on `PATH`.
    pub fn find() -> Result<Self, WrapperError> {
        for name in ["straycat-rs", "straycat-rs.exe"] {
            if let Some(p) = find_on_path(name) {
                return Ok(StraycatResampler::new(p));
            }
        }
        Err(WrapperError::Resampler(
            "could not find `straycat-rs` on PATH; download/build it from \
             https://github.com/UtaUtaUtau/straycat-rs or pass --straycat <path>"
                .to_string(),
        ))
    }
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    std::env::split_paths(&path_var)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

impl Resampler for StraycatResampler {
    fn render(
        &self,
        input_wav: &Path,
        output_wav: &Path,
        params: &ResampleParams,
    ) -> Result<(), WrapperError> {
        let args = straycat_args(input_wav, output_wav, params);
        let output = Command::new(&self.exe).args(&args).output().map_err(|e| {
            WrapperError::Resampler(format!("could not run {}: {e}", self.exe.display()))
        })?;
        if output.status.success() {
            return Ok(());
        }
        let detail = String::from_utf8_lossy(&output.stderr);
        let detail = if detail.trim().is_empty() {
            String::from_utf8_lossy(&output.stdout).into_owned()
        } else {
            detail.into_owned()
        };
        Err(WrapperError::Resampler(format!(
            "straycat-rs failed rendering {} (status {}): {}",
            input_wav.display(),
            output.status,
            detail.trim()
        )))
    }
}

/// Song-level render settings shared by every note.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderOptions {
    /// Tempo passed to the resampler as `!<bpm>`.
    pub tempo_bpm: f64,
    /// Seconds per beat (quarter note); also sets each note's length.
    pub beat_seconds: f64,
    /// Resampler velocity for every note.
    pub velocity: f64,
    /// Resampler volume for every note.
    pub volume: f64,
    /// Resampler flags string for every note.
    pub flags: String,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            tempo_bpm: DEFAULT_TEMPO_BPM,
            beat_seconds: DEFAULT_BEAT_SECONDS,
            velocity: 100.0,
            volume: 100.0,
            flags: String::new(),
        }
    }
}

/// A rendered song: 16-bit mono PCM samples plus their sample rate.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderedSong {
    /// Mono samples at `sample_rate`.
    pub samples: Vec<i16>,
    /// Sample rate in Hz (from the voicebank samples).
    pub sample_rate: u32,
}

/// Renders `notes` with `bank`/`resampler`: every sung note is
/// pitch-shifted by the resampler and trimmed or zero-padded to exactly
/// `beats * beat_seconds` long; rests become silence. Notes are simply
/// concatenated back-to-back (no preutterance crossfade — see the
/// crate README for that limitation).
///
/// # Errors
///
/// Returns [`WrapperError::Voicebank`] for a lyric the bank cannot
/// serve, [`WrapperError::Resampler`] if a render fails, and
/// [`WrapperError::Wav`] if a sample/render is not 16-bit mono PCM or
/// sample rates disagree.
pub fn render_song(
    notes: &[Note],
    bank: &Voicebank,
    resampler: &dyn Resampler,
    opts: &RenderOptions,
) -> Result<RenderedSong, WrapperError> {
    if notes.is_empty() {
        return Err(parse_error(
            "note sheet",
            0,
            "nothing to render: the note list is empty",
        ));
    }
    let work = WorkDir::create()?;
    let mut pieces: Vec<Piece> = Vec::with_capacity(notes.len());
    let mut sample_rate: Option<u32> = None;
    for (i, note) in notes.iter().enumerate() {
        let piece = match note.midi {
            None => Piece {
                beats: note.beats,
                samples: None,
            },
            Some(midi) => {
                let (rate, samples) =
                    render_note(i, midi, note, bank, resampler, opts, work.path())?;
                check_rate(rate, &mut sample_rate)?;
                Piece {
                    beats: note.beats,
                    samples: Some(samples),
                }
            }
        };
        pieces.push(piece);
    }
    let rate = sample_rate.unwrap_or(DEFAULT_SAMPLE_RATE);
    let mut out = Vec::new();
    for piece in &pieces {
        let want = (piece.beats * opts.beat_seconds * rate as f64).round() as usize;
        push_fitted(&mut out, piece.samples.as_deref(), want);
    }
    Ok(RenderedSong {
        samples: out,
        sample_rate: rate,
    })
}

/// One note's raw render, before fitting to its exact duration.
struct Piece {
    beats: f64,
    samples: Option<Vec<i16>>, // None = rest
}

fn check_rate(rate: u32, established: &mut Option<u32>) -> Result<(), WrapperError> {
    match established {
        None => {
            *established = Some(rate);
            Ok(())
        }
        Some(r) if *r == rate => Ok(()),
        Some(r) => Err(WrapperError::Wav(format!(
            "voicebank samples disagree on sample rate ({r} Hz vs {rate} Hz)"
        ))),
    }
}

fn push_fitted(out: &mut Vec<i16>, samples: Option<&[i16]>, want: usize) {
    let start = out.len();
    if let Some(s) = samples {
        let take = s.len().min(want);
        out.extend_from_slice(&s[..take]);
    }
    out.resize(start + want, 0);
}

fn render_note(
    index: usize,
    midi: i32,
    note: &Note,
    bank: &Voicebank,
    resampler: &dyn Resampler,
    opts: &RenderOptions,
    work: &Path,
) -> Result<(u32, Vec<i16>), WrapperError> {
    let entry = bank.entry(&note.lyric).ok_or_else(|| {
        WrapperError::Voicebank(format!(
            "voicebank {} has no sample for lyric {:?} (note {}); known aliases: {}",
            bank.dir().display(),
            note.lyric,
            index + 1,
            bank.alias_summary()
        ))
    })?;
    let src = bank.dir().join(&entry.file);
    if !src.is_file() {
        return Err(WrapperError::Voicebank(format!(
            "oto.ini lists sample {:?} but it is missing from {}",
            entry.file,
            bank.dir().display()
        )));
    }
    // Render from a temp copy so straycat-rs's WORLD feature cache
    // (.sc files) lands in the scratch dir, not the user's voicebank.
    let input = work.join(format!("note{index}_in.wav"));
    let output = work.join(format!("note{index}_out.wav"));
    std::fs::copy(&src, &input)?;
    let params = ResampleParams {
        pitch_midi: midi,
        velocity: opts.velocity,
        flags: opts.flags.clone(),
        offset_ms: entry.offset_ms,
        length_ms: note.beats * opts.beat_seconds * 1000.0,
        consonant_ms: entry.consonant_ms,
        cutoff_ms: entry.cutoff_ms,
        volume: opts.volume,
        modulation: 0.0,
        tempo_bpm: opts.tempo_bpm,
        pitchbend: "AA".to_string(),
    };
    resampler.render(&input, &output, &params)?;
    read_wav_i16(&output)
}

/// Scratch directory for per-note renders, removed on drop.
struct WorkDir(PathBuf);

impl WorkDir {
    fn create() -> Result<WorkDir, WrapperError> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("straycat_wrapper_{}_{}", std::process::id(), nanos));
        std::fs::create_dir_all(&dir)?;
        Ok(WorkDir(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Reads a 16-bit mono PCM WAV, returning `(sample_rate, samples)`.
fn read_wav_i16(path: &Path) -> Result<(u32, Vec<i16>), WrapperError> {
    let wav_err = |m: String| WrapperError::Wav(m);
    let mut reader = hound::WavReader::open(path)
        .map_err(|e| wav_err(format!("could not read {}: {e}", path.display())))?;
    let spec = reader.spec();
    if spec.channels != 1
        || spec.bits_per_sample != 16
        || spec.sample_format != hound::SampleFormat::Int
    {
        return Err(wav_err(format!(
            "{}: expected 16-bit mono PCM WAV, found {} channel(s), {} bits/sample, {:?}",
            path.display(),
            spec.channels,
            spec.bits_per_sample,
            spec.sample_format
        )));
    }
    let samples: Vec<i16> = reader
        .samples::<i16>()
        .collect::<Result<_, _>>()
        .map_err(|e| {
            wav_err(format!(
                "could not decode samples in {}: {e}",
                path.display()
            ))
        })?;
    Ok((spec.sample_rate, samples))
}

/// Writes a [`RenderedSong`] as a 16-bit mono PCM WAV file.
pub fn write_wav(path: &Path, song: &RenderedSong) -> Result<(), WrapperError> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: song.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)
        .map_err(|e| WrapperError::Wav(format!("could not create {}: {e}", path.display())))?;
    for s in &song.samples {
        writer
            .write_sample(*s)
            .map_err(|e| WrapperError::Wav(format!("could not write {}: {e}", path.display())))?;
    }
    writer
        .finalize()
        .map_err(|e| WrapperError::Wav(format!("could not finish {}: {e}", path.display())))?;
    Ok(())
}

/// The built-in test song, "Mary Had a Little Lamb" (public-domain
/// nursery rhyme), embedded from `notes/mary_had_a_little_lamb.tsv`.
pub const MARY_HAD_A_LITTLE_LAMB_TSV: &str = include_str!("../notes/mary_had_a_little_lamb.tsv");

/// Parses the built-in "Mary Had a Little Lamb" note sheet.
pub fn mary_had_a_little_lamb() -> Result<Vec<Note>, WrapperError> {
    parse_note_sheet(MARY_HAD_A_LITTLE_LAMB_TSV)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "straycat_wrapper_test_{}_{}_{}",
            std::process::id(),
            tag,
            n
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn note_name_to_midi_basics() {
        assert_eq!(note_name_to_midi("C4").unwrap(), 60);
        assert_eq!(note_name_to_midi("A4").unwrap(), 69);
        assert_eq!(note_name_to_midi("C5").unwrap(), 72);
        assert_eq!(note_name_to_midi("F#4").unwrap(), 66);
        assert_eq!(note_name_to_midi("Bb3").unwrap(), 58);
        assert_eq!(note_name_to_midi("Eb4").unwrap(), 63);
        assert_eq!(note_name_to_midi("c4").unwrap(), 60);
        assert!(note_name_to_midi("H4").is_err());
        assert!(note_name_to_midi("C").is_err());
        assert!(note_name_to_midi("").is_err());
        assert!(note_name_to_midi("C10").is_err()); // MIDI 132 > 127
    }

    #[test]
    fn midi_to_note_name_roundtrip() {
        assert_eq!(midi_to_note_name(60), "C4");
        assert_eq!(midi_to_note_name(69), "A4");
        assert_eq!(midi_to_note_name(61), "C#4");
        for midi in [0, 41, 60, 72, 96, 127] {
            assert_eq!(note_name_to_midi(&midi_to_note_name(midi)).unwrap(), midi);
        }
    }

    #[test]
    fn parse_note_sheet_rows() {
        let sheet = "# comment\nnote\tbeats\tlyric\nC4\t1\tla\nR\t0.5\t\nF#4\t2\tra\n";
        let notes = parse_note_sheet(sheet).unwrap();
        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].midi, Some(60));
        assert_eq!(notes[0].beats, 1.0);
        assert_eq!(notes[0].lyric, "la");
        assert_eq!(notes[1].midi, None);
        assert_eq!(notes[1].beats, 0.5);
        assert_eq!(notes[2].midi, Some(66));
        assert_eq!(notes[2].lyric, "ra");
    }

    #[test]
    fn parse_note_sheet_errors() {
        // Bad pitch on line 3.
        let err = parse_note_sheet("# c\nnote\tbeats\tlyric\nH4\t1\tla\n").unwrap_err();
        assert!(
            matches!(err, WrapperError::Parse { line: 3, .. }),
            "{err:?}"
        );
        // Sung note without a lyric.
        assert!(matches!(
            parse_note_sheet("C4\t1\t\n").unwrap_err(),
            WrapperError::Parse { line: 1, .. }
        ));
        // Non-positive beats.
        assert!(parse_note_sheet("C4\t0\tla\n").is_err());
        // Empty sheet.
        assert!(matches!(
            parse_note_sheet("# only comments\n\n").unwrap_err(),
            WrapperError::Parse { line: 0, .. }
        ));
    }

    #[test]
    fn parse_oto_ini_rows() {
        let oto = "a.wav=a,0,100,500,50,-20\nka.wav=ka?,10,20\n; comment\n\
                   d.wav=,1,2,3\n\
                   \"su.wav\"=\"su\",5,6,7,8,9\n";
        let entries = parse_oto_ini(oto).unwrap();
        // The `d.wav=,...` line has an empty alias: skipped, not an error.
        assert_eq!(entries.len(), 3);
        let a = &entries["a"];
        assert_eq!(a.file, "a.wav");
        assert_eq!(
            (a.offset_ms, a.consonant_ms, a.cutoff_ms),
            (0.0, 100.0, 500.0)
        );
        let ka = &entries["ka"]; // trailing '?' stripped, missing cutoff -> 0
        assert_eq!(
            (ka.offset_ms, ka.consonant_ms, ka.cutoff_ms),
            (10.0, 20.0, 0.0)
        );
        let su = &entries["su"]; // quotes stripped
        assert_eq!(su.file, "su.wav");
        assert_eq!(
            (su.offset_ms, su.consonant_ms, su.cutoff_ms),
            (5.0, 6.0, 7.0)
        );
    }

    #[test]
    fn parse_oto_ini_errors() {
        assert!(matches!(
            parse_oto_ini("no-equals-here\n").unwrap_err(),
            WrapperError::Parse { line: 1, .. }
        ));
        assert!(parse_oto_ini("a.wav=a,oops,0,0\n").is_err());
    }

    #[test]
    fn straycat_args_order_and_tempo_format() {
        let params = ResampleParams {
            pitch_midi: 72,
            ..Default::default()
        };
        let args = straycat_args(Path::new("in.wav"), Path::new("out.wav"), &params);
        assert_eq!(args.len(), 13);
        assert_eq!(args[0], "in.wav");
        assert_eq!(args[1], "out.wav");
        assert_eq!(args[2], "72"); // pitch
        assert_eq!(args[11], "!120"); // tempo: parser strips the '!'
        assert_eq!(args[12], "AA"); // flat pitchbend
    }

    /// Resampler double: records params and writes a fixed burst of
    /// constant samples, ignoring the input file's contents.
    struct FakeResampler {
        calls: RefCell<Vec<ResampleParams>>,
        rate: u32,
        frames: usize,
        value: i16,
    }

    impl Resampler for FakeResampler {
        fn render(
            &self,
            _input: &Path,
            output: &Path,
            params: &ResampleParams,
        ) -> Result<(), WrapperError> {
            self.calls.borrow_mut().push(params.clone());
            let spec = hound::WavSpec {
                channels: 1,
                sample_rate: self.rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let mut w = hound::WavWriter::create(output, spec).unwrap();
            for _ in 0..self.frames {
                w.write_sample(self.value).unwrap();
            }
            w.finalize().unwrap();
            Ok(())
        }
    }

    fn fake_bank() -> (PathBuf, Voicebank) {
        let dir = temp_dir("bank");
        // Content is irrelevant: the FakeResampler never reads it, but
        // the wrapper copies the file before "rendering".
        std::fs::write(dir.join("a.wav"), b"not really audio").unwrap();
        std::fs::write(dir.join("oto.ini"), "a.wav=a,10,100,-200,30,0\n").unwrap();
        let bank = Voicebank::load(&dir).unwrap();
        (dir, bank)
    }

    #[test]
    fn render_song_stitches_trims_and_pads() {
        let (dir, bank) = fake_bank();
        let fake = FakeResampler {
            calls: RefCell::new(Vec::new()),
            rate: 8000,
            frames: 2000, // 0.25 s burst; notes want 0.5 s and 1.0 s
            value: 1000,
        };
        let notes = vec![
            Note {
                midi: Some(60),
                beats: 1.0,
                lyric: "a".into(),
            },
            Note {
                midi: None,
                beats: 1.0,
                lyric: String::new(),
            },
            Note {
                midi: Some(64),
                beats: 2.0,
                lyric: "a".into(),
            },
        ];
        let opts = RenderOptions {
            tempo_bpm: 100.0,
            ..Default::default()
        };
        let song = render_song(&notes, &bank, &fake, &opts).unwrap();

        assert_eq!(song.sample_rate, 8000);
        assert_eq!(song.samples.len(), 16_000); // (1 + 1 + 2) beats * 0.5 s * 8000 Hz
        assert_eq!(song.samples[0], 1000);
        assert_eq!(song.samples[1999], 1000); // rendered burst
        assert_eq!(song.samples[2000], 0); // zero-padded to 0.5 s
        assert!(song.samples[4000..8000].iter().all(|&s| s == 0)); // rest
        assert_eq!(song.samples[8000], 1000); // second note
        assert_eq!(song.samples[9999], 1000);
        assert_eq!(song.samples[10_000], 0); // padded to 1.0 s

        let calls = fake.calls.borrow();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].pitch_midi, 60);
        assert_eq!(calls[0].length_ms, 500.0);
        assert_eq!(calls[0].tempo_bpm, 100.0);
        assert_eq!(
            (
                calls[0].offset_ms,
                calls[0].consonant_ms,
                calls[0].cutoff_ms
            ),
            (10.0, 100.0, -200.0)
        );
        assert_eq!(calls[1].pitch_midi, 64);
        assert_eq!(calls[1].length_ms, 1000.0);
        drop(calls);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn render_song_unknown_lyric_errors() {
        let (dir, bank) = fake_bank();
        let fake = FakeResampler {
            calls: RefCell::new(Vec::new()),
            rate: 8000,
            frames: 10,
            value: 0,
        };
        let notes = vec![Note {
            midi: Some(60),
            beats: 1.0,
            lyric: "zz".into(),
        }];
        let err = render_song(&notes, &bank, &fake, &Default::default()).unwrap_err();
        assert!(matches!(err, WrapperError::Voicebank(_)), "{err:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn built_in_mary_sheet_parses() {
        let notes = mary_had_a_little_lamb().unwrap();
        assert_eq!(notes.len(), 31);
        assert_eq!(notes[0].midi, Some(64)); // E4
        assert_eq!(notes[0].lyric, "m eh");
        assert!(notes.iter().all(|n| n.beats == 1.0));
        assert!(notes.iter().all(|n| n.midi.is_some()));
    }

    #[test]
    fn voicebank_load_merges_subfolder_oto_ini() {
        let dir = temp_dir("subbank");
        std::fs::create_dir_all(dir.join("CV")).unwrap();
        std::fs::write(dir.join("oto.ini"), "root.wav=root,0,0,0\n").unwrap();
        std::fs::write(dir.join("CV/oto.ini"), "ka.wav=ka,0,0,0\n").unwrap();
        let bank = Voicebank::load(&dir).unwrap();
        assert!(bank.entry("root").is_some());
        let ka = bank.entry("ka").expect("subfolder alias merged");
        // Sample paths from subfolders are rewritten relative to dir.
        assert_eq!(ka.file.replace('\\', "/"), "CV/ka.wav");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rizumu_sheets_parse_and_match_bank() {
        // Load the bank root: Voicebank::load merges the subfolders'
        // oto.ini files (CV/, CV_CVC/, CVC_CV/, CCV/, V/, ...), which
        // is where the sheets' consonant+vowel lyrics live.
        let bank_dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("voicebanks/Rizumu_Teion_English_VCCV");
        let bank = Voicebank::load(&bank_dir).unwrap();
        let sheets: [(&str, &str, usize); 3] = [
            (
                "twinkle",
                include_str!("../notes/rizumu_twinkle_twinkle.tsv"),
                42,
            ),
            (
                "hot_cross_buns",
                include_str!("../notes/rizumu_hot_cross_buns.tsv"),
                17,
            ),
            (
                "ode_to_joy",
                include_str!("../notes/rizumu_ode_to_joy.tsv"),
                30,
            ),
        ];
        for (name, sheet, expected) in sheets {
            let notes = parse_note_sheet(sheet).unwrap();
            assert_eq!(notes.len(), expected, "{name}");
            for note in &notes {
                if note.midi.is_some() {
                    assert!(
                        bank.entry(&note.lyric).is_some(),
                        "{name} lyric {:?} missing from Rizumu bank oto.inis",
                        note.lyric
                    );
                }
            }
        }
    }

    #[test]
    fn voicebank_load_missing_oto_errors() {
        let dir = temp_dir("nobank");
        let err = Voicebank::load(&dir).unwrap_err();
        assert!(matches!(err, WrapperError::Voicebank(_)), "{err:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
