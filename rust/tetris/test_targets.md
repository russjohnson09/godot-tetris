- [ ] **test_move_by_blocked_down** | `tetris_core::src/lib.rs::Game::move_by` | Currently locks piece when blocked downward with no wall kicks available; should verify behavior when obstacles exist in multiple kick directions. | None

- [ ] **test_held_piece_swap** | `tetris_core::src/lib.rs::Game::hold_piece` | Swaps held/active pieces correctly on first and second hold, but needs verification that can_hold is properly reset after locked piece; Potential bug: can_hold doesn't get reset when swapping with an already-held piece.

- [ ] **test_score_accumulation** | `tetris_core::src/lib.rs::Game::lock_piece` | Score multipliers (100/300/500/800) for 1/2/3/4 rows cleared, but needs edge case testing for consecutive clears and max score cap. | None

- [ ] **test_move_by_blocked_otherwise** | `tetris_core::src/lib.rs::Game::move_by` | Wall kick logic attempts multiple offsets including vertical kicks when horizontal blocked; potential bug: infinite loop if all orientations are permanently blocked without timeout handling. | None

- [ ] **test_snap_with_active_piece** | `tetris_core::src/lib.rs::Game::snapshot` | Returns cells with correct board state and falling piece positions, but needs verification that held_cells preview shows normalized coordinates for any shape/rotation; Potential bug: coordinate conversion to usize may panic if x/y exceed bounds.

- [ ] **test_rotated_cells** | `tetris_core::src/lib.rs::rotated_cells` | Rotation produces valid normalized cell offsets (min x and min y = 0), but needs edge case testing for corner cases like single-cell pieces or shapes with extreme dimensions; Potential bug: unwrap() calls without fallback if all cells have same coordinate.

- [ ] **test_full_row_clear** | `tetris_core::src/lib.rs::Game::clear_full_rows` | Clears full rows and shifts remaining rows down correctly, but needs verification that row shifting preserves column alignment when multiple adjacent rows are cleared; Potential bug: board reallocation may cause data loss or memory corruption.

- [ ] **test_move_by_blocked_down** | `tetris_core::src/lib.rs::Game::move_by` | Horizontal movement attempts wall kicks in vertical direction if blocked, but needs edge case testing for pieces trapped at walls with no valid kick positions; Potential bug: piece may get stuck or cause assertion failure when all orientations are invalid.
