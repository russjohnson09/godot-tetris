# straycat_wrapper

An example wrapper tool around
[straycat-rs](https://github.com/UtaUtaUtau/straycat-rs) — a Rust port of
straycat, a WORLD-based UTAU singing resampler (MIT). It follows the
"wrapper first" recommendation in
[docs/UTAU_RUST_SINGING_SYNTHESIS.MD](../../docs/UTAU_RUST_SINGING_SYNTHESIS.MD):
render a note list (+ a voicebank's `oto.ini`) through straycat-rs as an
external executable, and output a WAV — the same shape as
[`tts_wrapper`](../tts_wrapper/README.MD), with a pitch track as input.

straycat-rs is an *executable* resampler, not a library crate. Like every
UTAU resampler it is invoked once per note (see upstream
[src/parser.rs](https://raw.githubusercontent.com/UtaUtaUtau/straycat-rs/master/src/parser.rs)):

```text
straycat-rs <in.wav> <out.wav> <pitch> <velocity> <flags> <offset>
            <length> <consonant> <cutoff> <volume> <modulation>
            <tempo> <pitchbend>
```

This wrapper adds the song-level plumbing around that per-note call:

1. Parse a tab-delimited note sheet (`note <TAB> beats <TAB> lyric`,
   same shape as the sheets in [`soundboard/notes/`](../soundboard/notes/);
   `R` = rest). Here the lyric column is functional — it is the
   voicebank alias to sing.
2. Load a voicebank folder's `oto.ini` (alias → sample WAV + offset /
   consonant / cutoff).
3. For each pitched note, copy its sample to a scratch folder and run
   straycat-rs on it (pitch as a MIDI number, `length` = note duration
   in ms, tempo as `!<bpm>` — straycat-rs's tempo parser strips the
   leading `!`).
4. Trim/pad each render to exactly `beats × beat_seconds`, turn rests
   into silence, concatenate, and write one 16-bit mono WAV (via
   `hound`, the same WAV crate straycat-rs itself uses). `--play`
   plays the result through the default audio device (rodio, same
   version as `soundboard`).

## The test song

The built-in demo song is **"Mary Had a Little Lamb"** (public-domain
nursery rhyme; melody as in `../soundboard/notes/mary_had_a_little_lamb.tsv`).
Its lyrics are English ARPAbet diphone aliases, checked against
`masato_genki_retake/oto.ini` — every alias in the sheet appears there:
*Mary → m eh, r iy; had → hh ae; little → r ih, t uw; lamb → l ae, m -*,
etc. (see the sheet's header comment for the full word map). Where the
canonical melody holds "lamb"/"snow" across two beats, the hold is
written as two one-beat notes so each half of the word gets its own
alias; timing is unchanged. 31 notes × 0.5 s = a 15.5 s render at
the default tempo settings. Rendering this sheet still needs that
bank's sample WAVs, which are not bundled (see Requirements).

## Songs for the bundled Rizumu Teion bank

Three simple public-domain songs are written for the
`Rizumu_Teion_English_VCCV` bank already under
[`voicebanks/`](voicebanks/Rizumu_Teion_English_VCCV). Point
`--voicebank` at the bank **root**: like UTAU, the wrapper merges the
`oto.ini` files of its subfolders (`CV/`, `CV_CVC/`, `CVC_CV/`, `CCV/`,
`V/`, ...), whose `oto.ini` files are committed in this repo. (Earlier
versions targeted only the `V` subfolder, whose vowel-only aliases
made the songs unrecognizable; the merged bank gives every syllable
its consonant+vowel sample where the word has an onset.)

- `notes/rizumu_twinkle_twinkle.tsv` — "Twinkle Twinkle Little Star"
- `notes/rizumu_hot_cross_buns.tsv` — "Hot Cross Buns"
- `notes/rizumu_ode_to_joy.tsv` — "Ode to Joy" (vocalise on `la`)

The first two sheets use the closest available consonant+vowel alias
for each syllable (see each sheet's header comment for the word map);
"Ode to Joy" sings every note on `la`. A unit test parses all three
sheets and checks that every lyric exists in the committed bank
`oto.ini` files.

Important: the repo only contains the bank's `oto.ini` files; the
sample WAVs they reference are not bundled (they are large and
covered by `*.wav` in `.gitignore`). Download the Rizumu Teion
English VCCV bank from the links in its `Read Me.txt`, then either
copy its WAV files into the matching subfolders of
`voicebanks/Rizumu_Teion_English_VCCV/` or point `--voicebank` at the
downloaded copy's root folder. If a WAV is missing, rendering fails
with an error naming the missing sample.

Render any of the songs from the repository root (install straycat-rs
first — see Requirements below):

```sh
cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
    --straycat ./straycat-rs.exe \
    --voicebank rust/straycat_wrapper/voicebanks/Rizumu_Teion_English_VCCV \
    --song rust/straycat_wrapper/notes/rizumu_twinkle_twinkle.tsv

# Same pattern for the other two sheets:
cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
    --straycat ./straycat-rs.exe \
    --voicebank rust/straycat_wrapper/voicebanks/Rizumu_Teion_English_VCCV \
    --song rust/straycat_wrapper/notes/rizumu_hot_cross_buns.tsv --play

cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
    --straycat ./straycat-rs.exe \
    --voicebank rust/straycat_wrapper/voicebanks/Rizumu_Teion_English_VCCV \
    --song rust/straycat_wrapper/notes/rizumu_ode_to_joy.tsv --out ode_to_joy.wav
```

On Linux/macOS, omit `--straycat ./straycat-rs.exe` if `straycat-rs` is
on `PATH`, or replace it with the path to your Linux build. The GUI is
for playing individual lyrics with the keyboard; render whole songs
with the CLI commands above.

## Requirements

- **straycat-rs**: download a release binary from
  [github.com/UtaUtaUtau/straycat-rs/releases](https://github.com/UtaUtaUtau/straycat-rs/releases/latest/download/straycat-rs.exe)
  (Windows) and put it on `PATH`, or build it yourself and pass
  `--straycat <path>`. Building upstream on non-Windows: delete its
  `build.rs` (the script only embeds a Windows icon), per the upstream
  README's "How to compile" section; current upstream also denies
  warnings, so `RUSTFLAGS="--cap-lints allow" cargo build --release`
  is a practical workaround on Linux.
- **A voicebank** (folder with `oto.ini` + sample WAVs). None is
  bundled: voicebanks are tens to hundreds of MB and most forbid
  redistribution (see the research doc above). Any bank whose `oto.ini`
  contains the song sheet's aliases works — the built-in sheet targets
  the English diphone bank in `masato_genki_retake/`, so for a Japanese
  CV bank pass a `--song` sheet with romaji aliases such as `ma`.
  For a quick smoke test, a synthetic bank works too — but generate
  the samples as *harmonic* tones (fundamental + harmonics, like a
  sung vowel): WORLD's pitch tracking fails on pure sine waves, and
  straycat-rs then renders every note at a fixed wrong pitch
  (verified against straycat-rs 1.1.0 while developing this wrapper).

## Usage

```sh
# Render the built-in song to mary_had_a_little_lamb.wav
cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
    --voicebank path/to/voicebank

# …and play it back
cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
    --voicebank path/to/voicebank --play

# Your own song sheet / output path / tempo / resampler flags
cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
    --voicebank path/to/voicebank --song my-song.tsv --out my-song.wav \
    --tempo 90 --straycat path/to/straycat-rs --flags "B30g-40"
```

As a library:

```rust
use straycat_wrapper::{render_song, StraycatResampler, Voicebank};
use std::path::Path;

let bank = Voicebank::load(Path::new("my_voicebank"))?;
let resampler = StraycatResampler::find()?; // or StraycatResampler::new(path)
let song = straycat_wrapper::mary_had_a_little_lamb()?;
let rendered = render_song(&song, &bank, &resampler, &Default::default())?;
straycat_wrapper::write_wav(Path::new("mary.wav"), &rendered)?;
```

The `Resampler` trait is the seam: `StraycatResampler` spawns the real
executable, and the unit tests substitute a fake that records its
parameters and writes a fixed burst — so `cargo test` exercises the
whole parse/render/stitch pipeline without the external binary.

## Limitations (deliberate, for an example)

- Notes are concatenated back-to-back: no preutterance/overlap
  crossfading between notes (oto.ini's preutterance/overlap values are
  parsed but unused). Real UTAU wavtools blend note joins; this
  wrapper trades that polish for a single simple stitch rule.
- Flat pitchbend (`AA`) for every note — no vibrato/portamento curves.
- Voicebank samples and renders must be 16-bit mono PCM WAV (the
  usual voicebank format); anything else is a clear error.
- The built-in sheet's lyrics are English diphone aliases approximating
  each word (see the sheet's header comment); other voicebanks need a
  sheet written for their alias set.

## Tests

```sh
cargo test --manifest-path rust/straycat_wrapper/Cargo.toml
```

Covers pitch-name ↔ MIDI conversion, note-sheet and oto.ini parsing
(including error line numbers), the straycat-rs argument order/tempo
formatting, and a full `render_song` run against a fake resampler
(trim/pad/rest stitching, parameters passed per note). The real-binary
path was verified manually end-to-end during development.
