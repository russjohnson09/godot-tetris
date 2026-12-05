This is a tetris library with a tetris_core handling the main logic.

## Wall Kicks and Movement

`tetris_core` implements flexible wall kicks and movement handling:
- **Rotation Wall Kicks:** When rotating a piece, the engine attempts the current position followed by multiple horizontal and vertical/floor kick offsets (such as shifting left/right or up) to successfully fit the piece against walls or obstacles.
- **Horizontal Movement Kicks (Slide/Bump):** When moving a piece horizontally (`move_by`), if the direct destination is blocked, the engine checks minor vertical adjustments (`dy in [0, -1, 1]`) to allow sliding or bumping over minor obstacles or floor edges.
- **Downward Movement:** Blocked downward movement causes the piece to immediately lock in place.