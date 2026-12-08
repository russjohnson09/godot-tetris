# Othello — General Health Check

Date: 2026-12-07  
Scope: Full source scan of `src/` (library, main app, bins, tests).

---

## Summary

No compiler errors or test failures. The codebase is clean and functional.  
This report documents potential bugs, dead-code candidates, and code-duplication risks found during a manual audit.

---

## 1. Confirmed / Likely Bugs

### 1.1 Asset image paths in `src/main.rs::new()` (lines 72–74)
```rust
let board_image = Image::from_path(_ctx, "/board.png")?;
let black_image = Image::from_path(_ctx, "/black_piece.png")?;
let white_image = Image::from_path(_ctx, "/white_piece.png")?;
```
The app adds `./assets` as a resource path via `ContextBuilder::add_resource_path("./assets")`.  
ggez resolves paths relative to registered resource paths. A leading `/` is **not** standard ggez convention; the existing sound paths use `"assets/place.wav"` without a leading slash.  
**Risk:** If ggez does not strip the leading slash, the lookup becomes `./assets//board.png`, which may fail on some platforms or ggez versions.  
**Recommendation:** Change to `"assets/board.png"`, `"assets/black_piece.png"`, `"assets/white_piece.png"` for consistency with sound paths and existence checks earlier in the same function.

### 1.2 `src/asset_gen.rs` panics on I/O failure (lines 18, 51, 84, 121–124)
`generate_assets()` and `generate_sounds()` use `.unwrap()` on `fs::create_dir_all`, `Image::save`, and `fs::write`.  
**Impact:** Disk-full, permission, or path errors crash the binary instead of surfacing a user-friendly error.  
**Severity:** Low — runs only at startup when assets are missing; write failures are rare.  
**Recommendation:** Return `Result<(), std::io::Error>` and let `main.rs` handle/log gracefully.

### 1.3 Silent sound failure in `src/main.rs::play_sound()` (lines 91–99)
```rust
fn play_sound(&self, filename: &str) {
    if let Some(handle) = &self._stream_handle {
        if let Ok(file) = File::open(filename) {
            if let Ok(source) = rodio::Decoder::new(BufReader::new(file)) {
                let _ = handle.mixer().add(source);
            }
        }
    }
}
```
Missing/unreadable audio files are silently ignored. Useful for dev, but in production the user hears nothing without feedback.  
**Recommendation:** Emit a debug `eprintln!` or log when `File::open` or `Decoder::new` fails.

---

## 2. Dead-code Candidates / Unused Items

| Location | Item | Status | Notes |
|----------|------|--------|-------|
| `src/asset_gen.rs:4` | `#[allow(dead_code)] generate_assets` | **Not dead** | Called from `main.rs::new()` and `src/bin/generate_assets.rs` |
| `src/asset_gen.rs:87` | `#[allow(dead_code)] generate_sounds` | **Not dead** | Called from `main.rs::new()` and `src/bin/generate_sounds.rs` |
| `src/render_shared.rs` | All functions (`draw_board_image`, `draw_grid_lines`, `draw_pieces`, `render_frame_to_image`, `font_bitmap`, `draw_char`, `draw_text`, `draw_status_text`) | **Used** | Consumed by `src/bin/generate_video.rs` and the internal test `test_output_game_over_screen` |
| `src/ai.rs` | `Ai::get_best_move` | **Used** | Called from `main.rs::update()`, `generate_video.rs`, and tests |
| `src/game.rs` | All methods | **Used** | Core game logic |

**Conclusion:** No truly dead public/private items found. The `#[allow(dead_code)]` attributes in `asset_gen.rs` are unnecessary but harmless; they can be removed.

---

## 3. Code Duplication (Maintainability Risk)

### 3.1 Grid-line and piece rendering duplicated
- `src/main.rs` methods `draw_grid_lines()` (lines 101–130) and `draw_pieces()` (lines 132–198)
- `src/render_shared.rs` free functions `draw_grid_lines()` (lines 31–59) and `draw_pieces()` (lines 62–104)

**Context:** Task 33 requested shared rendering for `generate_video.rs`. The shared module was created but the original `main.rs` methods were kept.  
**Risk:** Future visual changes must be applied in two places.  
**Recommendation:** Refactor `main.rs` to call `render_shared::draw_grid_lines()` / `render_shared::draw_pieces()` (or unify via a trait / canvas abstraction).

### 3.2 Move-placement logic duplicated across three event handlers
The sequence:
1. Compute `valid_moves`
2. `get_flipped_pieces(r, c, player)`
3. Sort flipped by Manhattan distance
4. Play `place.wav`
5. Build `FlipAnimation` queue with staggered delays
6. Call `board.make_move(r, c)`

appears in:
- `src/main.rs::update()` (AI turn, lines 240–277)
- `src/main.rs::key_down_event()` ('R' key, lines 531–570)
- `src/main.rs::mouse_button_down_event()` (left click, lines 643–675)

**Risk:** Bug fixes or timing tweaks must be mirrored thrice.  
**Recommendation:** Extract into a private method `fn queue_flip_animations(&mut self, r: usize, c: usize, player: Player)`.

---

## 4. Minor Observations

- `src/bin/generate_video.rs:58` — `image::Delay::from_numer_denom_ms(100, 1)` yields a 100 ms frame delay. Suitable for a review GIF; not a bug.
- `src/render_shared.rs` font bitmap covers only ASCII used by status text; extended characters would render as blanks. Not a problem for current English UI.
- `src/tests.rs` imports `crate::asset_gen` but the test `test_output_game_over_screen` runs asset generation at test time. Acceptable for an integration-style test.

---

## 5. Verification Commands

```sh
# Compile check (library, bins, tests)
cargo check --tests

# Run unit tests
cargo test
```

**Result (2026-12-07):** Both pass cleanly. Zero compiler warnings.

---

## 6. Action Items (Optional)

| Priority | Item | Effort |
|----------|------|--------|
| High | Fix image paths in `main.rs::new()` (use `assets/...`) | Trivial |
| Medium | Remove `#[allow(dead_code)]` from `asset_gen.rs` | Trivial |
| Medium | Add logging to `play_sound()` on failure | Small |
| Medium | Extract shared move-placement helper in `main.rs` | Medium |
| Low | Unify `draw_grid_lines` / `draw_pieces` between `main.rs` and `render_shared.rs` | Medium |

---

*End of report.*
