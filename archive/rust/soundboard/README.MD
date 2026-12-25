# soundboard

A small, sharable Rust sound library. It synthesizes simple melodies in
memory as 16-bit PCM WAV data and can play them through the default audio
output device (via [rodio](https://crates.io/crates/rodio) 0.23, the same
audio backend used by `rust/othello`).

It ships with seven built-in tunes: **"Twinkle Twinkle Little Star"**, the
opening phrase of **"All Star" by Smash Mouth**, **"Mary Had a Little Lamb"**,
Beethoven's **"Ode to Joy"**, the riff from **"Freak on a Leash" by Korn**,
the synth riff from **"Funkytown" by Lipps Inc.**, and an original short
**"You Win" jingle** (a gentle C-major phrase that rises to C5 and steps back
down to a held C5, used by Klondike Solitaire's win celebration). Unlike the
other tunes, the jingle is synthesized quietly and softly — peak amplitude
`YOU_WIN_JINGLE_AMPLITUDE` (0.30 instead of 0.8) via `synthesize_melody_soft`,
with warmer harmonics, smooth fades, and a gentle decay — so a win doesn't
blare like a PC motherboard speaker. The notes for all tunes live in
human-readable, tab-delimited note sheets — `notes/twinkle_twinkle.tsv`,
`notes/all_star_opening.tsv`, `notes/mary_had_a_little_lamb.tsv`,
`notes/ode_to_joy.tsv`, `notes/freak_on_a_leash.tsv`,
`notes/funkytown.tsv`, and `notes/you_win_jingle.tsv` — not in Rust code. They are embedded in the
binary at compile time (`include_str!`) and parsed into notes on demand, so
editing a tune only means editing its `.tsv` file.

The crate is built as both a shared library (`cdylib` — `.so`/`.dll`/`.dylib`)
and a normal Rust library (`rlib`), so other projects can either depend on it
as a crate or load the shared object.

## Note sheet format

One note per line, fields separated by **tabs**:

```tsv
# comment lines (starting with '#') and blank lines are ignored
note	beats	lyric
C4	1	Twinkle, twinkle, little star,
R	0.5	a rest
F#4	2	
```

- **`note`** — a pitch name: letter `A`–`G` (case-insensitive), optional
  `#`/`b` accidental, octave number (`C4`, `F#4`, `Bb3`, `c5`). `R`, `REST`
  or `-` is a rest (silence). Frequencies use equal temperament, A4 = 440 Hz.
- **`beats`** — length in quarter notes (`1` = quarter, `0.5` = eighth,
  `2` = half). Must be a positive number.
- **`lyric`** — optional, for humans only; ignored during playback. Any
  further columns are ignored too.

The `note/beats/lyric` header row is optional, CRLF line endings are fine,
and invalid rows are reported with their line number.

## Usage

```rust
use soundboard::Soundboard;

let board = Soundboard::new()?;      // opens the default output device
board.play_twinkle_twinkle()?;       // queues the tune (non-blocking)
board.play_all_star()?;              // queues the All Star opening phrase
board.play_freak_on_a_leash()?;      // queues the Freak on a Leash riff
board.play_funkytown()?;             // queues the Funkytown synth riff
board.play_you_win_jingle()?;        // queues the short "you win" fanfare
```

On this crate's own `Soundboard` errors are reported as
`soundboard::SoundboardError` (`NoAudioDevice` when no output device is
available, `Decode` when WAV bytes can't be decoded).

For use without audio hardware, the tunes are also available as raw WAV bytes:

```rust
let wav: Vec<u8> = soundboard::twinkle_twinkle_wav();
std::fs::write("twinkle.wav", wav)?;

let wav: Vec<u8> = soundboard::all_star_opening_wav();
std::fs::write("all-star.wav", wav)?;
```

### Building your own melody

In code, from individual notes:

```rust
use soundboard::{synthesize_melody, Note, C4, E4, G4};

let melody = [
    Note::new(C4, 1.0),
    Note::new(E4, 1.0),
    Note::new(G4, 2.0),
];
let wav = synthesize_melody(&melody, 0.5); // 0.5 = seconds per beat
```

Or as a note sheet (see the format above) — from a string, or from a file:

```rust
let notes = soundboard::load_note_sheet("notes/twinkle_twinkle.tsv")?;
let wav = soundboard::synthesize_melody(&notes, soundboard::DEFAULT_BEAT_SECONDS);
board.play_wav(&wav)?;
```

Sheet problems are reported as `soundboard::NoteSheetError` (`Io` when the
file can't be read, `Parse` with the offending line number otherwise). The
built-in tunes are also exposed parsed, via `soundboard::twinkle_twinkle()`,
`soundboard::all_star_opening()`, and `soundboard::you_win_jingle()` (with
`*_wav()` variants for each), and their raw sheets via
`TWINKLE_TWINKLE_SHEET` / `ALL_STAR_OPENING_SHEET`.

## Demo binary

Execute all cargo commands from the repository root:

```sh
cargo run --manifest-path rust/soundboard/Cargo.toml --release            # play Twinkle Twinkle Little Star
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- allstar # play the All Star opening phrase
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- mary    # play Mary Had a Little Lamb
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- ode     # play Ode to Joy
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- freak   # play Freak on a Leash
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- funky   # play the Funkytown synth riff
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- win     # play the "you win" jingle
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- out.wav # write the Twinkle tune to a WAV file instead
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- allstar all-star.wav # write the All Star WAV instead
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- notes/twinkle_twinkle.tsv       # play a note sheet file
cargo run --manifest-path rust/soundboard/Cargo.toml --release -- my-song.tsv my-song.wav         # note sheet -> WAV file
```

## Testing

```sh
cargo test --manifest-path rust/soundboard/Cargo.toml
```

The tests verify the note-sheet parsing (pitches, rests, error line
numbers, the shipped `.tsv` files), the synthesized WAV header/sizes, that
the audio is not silent, and that rodio can decode the generated WAV — none
of which require audio hardware.
