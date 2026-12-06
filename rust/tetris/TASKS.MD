# Reliability

- Implement robust state validation and boundary checking for all shape movements and rotations to prevent unexpected panics or out-of-bounds index access.
- Add comprehensive unit test coverage for edge cases such as game over scenarios, wall-kick cascades, and rapid inputs.
- Ensure thread-safe and reliable event propagation between the core game logic and the rendering/audio layer without message dropping or channel congestion.
- Handle delta time variations gracefully in the game loop to avoid skipped ticks or erratic falling speeds under frame rate drops.

# Features & Enhancements

## Sound Enhancements
- Replace the single harsh tone line clear sound with a harmonious, multi-note melodic jingle.
- Ensure the jingle playback is non-blocking and smoothly triggered on clearing one or more rows.

## Piece Aesthetics & Differentiation
- Update the piece color palette to use vibrant, distinct colors.
- Ensure each of the 7 tetrad shapes is uniquely identifiable by its assigned color.
