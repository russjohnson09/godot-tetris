# Audit Record: tetris

## Overview

This audit covers the `rust/tetris` workspace containing `tetris_core` (pure logic), `app` (ggez frontend), and `tetris_godot` (Godot extension).

## Security Audit

### Dependencies

- `tetris_core`: No external dependencies. Pure Rust logic for game rules.
- `app`: Uses `ggez 0.9` for rendering. See `cargo audit` recommendations in plan.
- `tetris_godot`: Uses `godot 0.2` for Godot integration. Single `unsafe impl ExtensionLibrary` as required by godot-rust.

### Code Review

- No `unsafe` blocks in `tetris_core` (Tier A pure logic).
- `unwrap()` usage: See test_targets.md for edge cases requiring verification.
- Error handling: Uses `Result` propagation in core logic.

## Test Coverage

### Current Tests (9 tests in tetris_core)

1. `test_full_row_clear` - Verifies row clearing and shifting
2. `test_held_piece_swap` - Tests hold mechanics
3. `test_game_over_and_board_reset` - Game over condition and board reset
4. `test_move_by_blocked_down` - Piece locking when blocked downward
5. `test_move_by_blocked_otherwise` - Wall kick behavior
6. `test_rotated_cells` - Rotation logic and normalization
7. `test_score_accumulation` - Scoring for line clears (100/300/500/800)
8. `test_snap_with_active_piece` - Snapshot includes active piece
9. `test_make_next_line_blocks` - Line block generation

### Known Gaps (from test_targets.md)

See `test_targets.md` for 8 specific behaviors requiring additional unit tests:
- Wall kick edge cases when obstacles exist in multiple directions
- Hold piece `can_hold` reset verification
- Score accumulation for consecutive clears and max score cap
- Snapshot coordinate bounds checking
- Rotation normalization for extreme shapes
- Full row clear with multiple adjacent rows

## Lint Status

### Formatting
- `cargo fmt --check`: Passing (after Phase 1 fix in ai.rs)

### Clippy
- Warnings fixed: needless_range_loop, bool_assert_comparison, double_comparisons
- Tier A crate (`tetris_core`): Should enable `pedantic` warnings per plan tier table
- Tier B (app): Standard `all` warnings
- Tier C (tetris_godot): Standard `all` warnings, `unsafe_code` = warn (required)

## Recommendations

1. **Phase 1**: Enable `[workspace.lints]` with Tier A settings for `tetris_core`
2. **Phase 3**: Add tests from `test_targets.md` and raise coverage floor
3. **Docs**: Add `missing_docs` lint for `tetris_core` public API
4. **Audit**: Run `cargo audit` and `cargo deny check` per schedule (Phase 4)

## References

- Plan: `docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD`
- Test targets: `test_targets.md`
- Security summaries: `rust/openrouter_chat/SECURITY_SUMMARY.MD` (precedent)
