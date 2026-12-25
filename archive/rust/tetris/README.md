This is a tetris library with a tetris_core handling the main logic.

## Screenshot

![Tetris ggez demo mid-game](screenshots/tetris.png)

Captured in demo mode with a few pieces pre-settled.
Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

## Wall Kicks and Movement

`tetris_core` implements flexible wall kicks and movement handling:
- **Rotation Wall Kicks:** When rotating a piece, the engine attempts the current position followed by multiple horizontal and vertical/floor kick offsets (such as shifting left/right or up) to successfully fit the piece against walls or obstacles.
- **Horizontal Movement Kicks (Slide/Bump):** When moving a piece horizontally (`move_by`), if the direct destination is blocked, the engine checks minor vertical adjustments (`dy in [0, -1, 1]`) to allow sliding or bumping over minor obstacles or floor edges.
- **Downward Movement:** Blocked downward movement causes the piece to immediately lock in place.

## Audio Events (ggez app)

The ggez application (`app`) synthesizes and plays a simple A4 square wave (440 Hz) whenever a line clear event (`GameEvent::RowsCleared`) is received from `tetris_core`:

The clippy configuration for this crate is defined in `docs/technical/CLIPPY_TOML.MD`.

- **Synthesized Audio:** Uses the `hound` crate to construct an in-memory WAV stream containing a 440 Hz square wave.
- **Event-Driven Playback:** Listens for `GameEvent::RowsCleared(count)` with `count > 0` coming from the core event channel and plays the square wave tone via ggez audio sources.
- **Synthesized Audio:** Uses the `hound` crate to construct an in-memory WAV stream containing a 440 Hz square wave.
- **Event-Driven Playback:** Listens for `GameEvent::RowsCleared(count)` with `count > 0` coming from the core event channel and plays the square wave tone via ggez audio sources.