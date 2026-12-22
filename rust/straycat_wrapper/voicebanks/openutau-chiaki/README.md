# CHiAKi / OpenUtau-chiaki

A minimal **Chiaki UTAU (OpenUtau)** voicebank for rendering the simple English song **"Hello Chiaki"**.

## What's here

- `oto.ini` — alias → sample WAV mapping (offset, consonant, cutoff).
- Sample WAVs — one per alias (`a.wav`, `e.wav`, ..., `yi.wav`, etc.), all 16‑bit mono PCM.
- Folder structure mirrors the UTAU convention: `CV/` (consonant+vowel syllables), `V/` (vowel-only aliases).

## Quick start: render the song

1. Install the real `straycat-rs` resampler (Linux/macOS):
   - Download the latest release binary from [github.com/UtaUtaUtau/straycat-rs/releases](https://github.com/UtaUtaUtau/straycat-rs/releases/latest/download/straycat-rs.exe) and put it on your `PATH`, **or**
   - Build it yourself and pass `--straycat <path-to-bin>`.
2. Run the wrapper against the voicebank and the song sheet:

   ```sh
   cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
       --voicebank rust/straycat_wrapper/voicebanks/openutau-chiaki \
       --song rust/straycat_wrapper/notes/openutau_chiaki_song.tsv \
       --out openutau_chiaki_song.wav
   ```

3. Play it back:

   ```sh
   cargo run --release --manifest-path rust/straycat_wrapper/Cargo.toml -- \
       --voicebank rust/straycat_wrapper/voicebanks/openutau-chiaki \
       --song rust/straycat_wrapper/notes/openutau_chiaki_song.tsv \
       --out openutau_chiaki_song.wav --play
   ```

## Song sheet (`notes/openutau_chiaki_song.tsv`)

Tab-delimited: `note<TAB>beats<TAB>lyric`. Header row skipped. `R` = rest.

| line | midi | beats | lyric |
|------|------|-------|-------|
| C4    | 60   | 1     | ha    |
| C4    | 60   | 1     | ha    |
| D4    | 62   | 1     | ka    |
| D4    | 62   | 1     | ti    |
| E4    | 64   | 1     | si    |
| E4    | 64   | 1     | hi    |
| F4    | 67   | 1     | a     |
| G4    | 79   | 2     | ha    |
| G4    | 79   | 1     | ha    |
| A4    | 69   | 1     | so    |
| A4    | 69   | 1     | ra    |
| G4    | 79   | 2     | tu    |
| F4    | 67   | 1     | re    |
| E4    | 64   | 1     | ha    |
| D4    | 62   | 1     | ha    |
| C4    | 60   | 2     | a     |

## Aliases in `oto.ini`

Vowel aliases (from `V/`): `a`, `e`, `i`, `o`, `u`.  
Consonant+vowel CV syllables (from `CV/`): `ka`, `ke`, `ki`, `ko`, `ku`, `sa`, `se`, `si`, `so`, `su`, `ta`, `te`, `ti`, `to`, `tu`, `na`, `ne`, `ni`, `no`, `nu`, `ha`, `he`, `hi`, `ho`, `hu`, `ma`, `me`, `mi`, `mo`, `mu`, `ra`, `re`, `ri`, `ro`, `ru`, `wa`, `we`, `wi`, `wo`, `wu`, `ya`, `ye`, `yi`, `yo`, `yu`.

Full list of sample files: `a.wav`, `e.wav`, `i.wav`, `o.wav`, `u.wav`, `ka.wav`, … `yu.wav` (all 44 KB each).

## Usage notes

- The wrapper parses the TSV rows as `note<TAB>beats<TAB>lyric`. `R` marks rests (silence).
- Lyrics are ARPAbet diphone aliases matching entries in `oto.ini`.
- Default tempo is 120 BPM, beat length 0.5 s per quarter note.
- To override: add `--tempo <BPM>` and/or `--beat-seconds <F>`.

## References

- `README.md` (parent dir) — general straycat_wrapper documentation.
- `docs/UTAU_RUST_SINGING_SYNTHESIS.MD` — synthesis workflow overview.
- `straycat-rs`: [github.com/UtaUtaUtau/straycat-rs](https://github.com/UtaUtaUtau/straycat-rs) — external resampler executable.
