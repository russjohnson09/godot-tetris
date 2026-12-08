# Architecture Overview

The application is structured into two primary workspace crates (excluding the Godot binding crate):

1. **`tetris_core`**: Pure Rust core game logic crate. It contains no graphics or audio dependencies, making it fully testable via unit tests.
   - **`Game` struct**: Manages the board state (`[[bool; BOARD_WIDTH]; BOARD_HEIGHT]`), active piece position (`x`, `y`), shape index, rotation, score, fall accumulator, hold mechanics, and event emission (`std::sync::mpsc::Sender<GameEvent>`).
   - **`GameSnapshot` struct**: Serialized state representation containing board cells, falling piece cells, current score, and held piece preview cells for rendering.
   - **`GameEvent` enum**: Communicates gameplay actions and states (`Moved`, `RotatedClockwise`, `RotatedCounterclockwise`, `Held`, `Locked`, `RowsCleared`, `GameOver`) to external observers.

2. **`app`**: Desktop application built using the `ggez` game framework and `hound` for audio generation/WAV synthesis.
   - **`App` struct**: Implements `ggez::event::EventHandler`. Manages the `Game` instance, event receiver channel (`std::sync::mpsc::Receiver<GameEvent>`), displayed state snapshot, and sound effects.
   - **Audio Subsystem**: Currently synthesizes a single-frequency square wave using `hound` and plays it via `ggez::audio` upon clearing rows.
   - **Rendering Subsystem**: Renders the game board, falling piece, sidebar, score, and held piece preview onto a `ggez::graphics::Canvas`.

3. **Libraries Used**:
   - `ggez` (0.9.x): 2D game framework (rendering, audio, event loop, keyboard input).
   - `hound`: WAV audio writing/handling for synthesized sound data.
