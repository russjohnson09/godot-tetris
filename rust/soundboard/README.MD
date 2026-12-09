# soundboard

A small, sharable Rust sound library. It synthesizes simple melodies in
memory as 16-bit PCM WAV data and can play them through the default audio
output device (via [rodio](https://crates.io/crates/rodio) 0.23, the same
audio backend used by `rust/othello`).

It ships with one built-in tune: **"Twinkle Twinkle Little Star"**.

The crate is built as both a shared library (`cdylib` — `.so`/`.dll`/`.dylib`)
and a normal Rust library (`rlib`), so other projects can either depend on it
as a crate or load the shared object.

## Usage

```rust
use soundboard::Soundboard;

let board = Soundboard::new()?;      // opens the default output device
board.play_twinkle_twinkle()?;       // queues the tune (non-blocking)
```

On this crate's own `Soundboard` errors are reported as
`soundboard::SoundboardError` (`NoAudioDevice` when no output device is
available, `Decode` when WAV bytes can't be decoded).

For use without audio hardware, the tune is also available as raw WAV bytes:

```rust
let wav: Vec<u8> = soundboard::twinkle_twinkle_wav();
std::fs::write("twinkle.wav", wav)?;
```

### Building your own melody

```rust
use soundboard::{synthesize_melody, Note, C4, E4, G4};

let melody = [
    Note::new(C4, 1.0),
    Note::new(E4, 1.0),
    Note::new(G4, 2.0),
];
let wav = synthesize_melody(&melody, 0.5); // 0.5 = seconds per beat
```

## Demo binary

```sh
cargo run --release            # play Twinkle Twinkle Little Star
cargo run --release -- out.wav # write the tune to a WAV file instead
```

## Testing

```sh
cargo test
```

The tests verify the melody data, the synthesized WAV header/sizes, that the
audio is not silent, and that rodio can decode the generated WAV — none of
which require audio hardware.
