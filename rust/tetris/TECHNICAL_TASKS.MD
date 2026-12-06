# Technical Tasks

## Reliability
- [ ] Implement strict bounds checking and explicit error/option returns for shape rotation and grid offset calculations to eliminate any potential index out-of-bounds panics.
- [ ] Add unit tests for full game-over condition and board reset logic when pieces spawn into occupied cells.
- [ ] Implement bounded or non-blocking event channel handling / draining strategies to prevent message backlog under high event frequencies.
- [ ] Add sub-frame accumulation clamping or fixed-timestep update loops in `App::update` to gracefully handle large delta time spikes.

## Features & Enhancements

### Sound Enhancements
- [ ] Modify WAV audio synthesis in `App::new` to generate a multi-note arpeggio or melodic jingle instead of a single flat frequency tone.
- [ ] Implement multi-note or smooth audio playback trigger logic in `App::receive_events` when `RowsCleared(count)` occurs with `count > 0`.

### Piece Aesthetics & Differentiation
- [ ] Define a distinct, vibrant color palette mapping each of the 7 tetrad shape indices (I, O, T, S, Z, J, L) to unique RGB colors in `app/src/main.rs`.
- [ ] Update board cell rendering and preview cell rendering to use the shape-specific color corresponding to each block.
