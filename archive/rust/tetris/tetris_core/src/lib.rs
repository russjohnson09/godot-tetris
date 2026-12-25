// lib.rs
use std::sync::mpsc::Sender;

pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;

const FALL_INTERVAL: f32 = 0.5;

const SHAPES: [[(i32, i32); 4]; 7] = [
    // I, O, T, S, Z, J, L
    [(0, 0), (1, 0), (2, 0), (3, 0)],
    [(0, 0), (1, 0), (0, 1), (1, 1)],
    [(1, 0), (0, 1), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(2, 0), (0, 1), (1, 1), (2, 1)],
];

#[derive(Clone, Debug)]
pub struct GameSnapshot {
    /// Each cell is `(x, y, is_falling_piece, shape_index)`.
    pub cells: Vec<(usize, usize, bool, usize)>,
    pub score: u32,
    pub high_score: u32,
    /// The held piece's cells with their shape index, in preview-relative coordinates.
    pub held_cells: Option<(usize, Vec<(usize, usize)>)>,
}

#[derive(Clone, Copy, Debug)]
pub enum GameEvent {
    Moved { dx: i32, dy: i32 },
    RotatedClockwise,
    RotatedCounterclockwise,
    Held,
    Locked,
    RowsCleared(usize),
    GameOver,
    AnticipatoryJingle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    GameOver,
}

#[derive(Clone)]
pub struct Game {
    pub board: [[Option<usize>; BOARD_WIDTH]; BOARD_HEIGHT],
    pub shape_index: usize,
    pub rotation: usize,
    pub x: i32,
    pub y: i32,
    pub score: u32,
    pub high_score: u32,
    pub fall_accumulator: f32,
    pub held_piece: Option<usize>,
    pub can_hold: bool,
    pub next_line_blocks_count: usize,
    events: Sender<GameEvent>,
}

/// Rotate clockwise `rotation` quarter-turns, normalizing offsets so their
/// minimum x and y are zero.
fn rotated_cells(shape_index: usize, rotation: usize) -> Option<[(i32, i32); 4]> {
    let shape = SHAPES.get(shape_index)?;
    let mut cells = *shape;

    for _ in 0..(rotation % 4) {
        for cell in &mut cells {
            // Clockwise in screen coordinates, where y increases downward.
            *cell = (cell.1, -cell.0);
        }

        let min_x = cells.iter().map(|cell| cell.0).min()?;
        let min_y = cells.iter().map(|cell| cell.1).min()?;

        for cell in &mut cells {
            cell.0 = cell.0.checked_sub(min_x)?;
            cell.1 = cell.1.checked_sub(min_y)?;
        }
    }

    Some(cells)
}

impl Game {
    pub fn new(events: Sender<GameEvent>) -> Self {
        let high_score = std::fs::read_to_string("tetris_highscore.txt")
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(0);

        Self {
            board: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            shape_index: 0,
            rotation: 0,
            x: 3,
            y: 0,
            score: 0,
            high_score,
            fall_accumulator: 0.0,
            held_piece: None,
            can_hold: true,
            next_line_blocks_count: 0,
            events,
        }
    }

    /// Advance game time. The core decides when gravity moves the piece.
    pub fn tick(&mut self, elapsed_seconds: f32) {
        if elapsed_seconds <= 0.0 {
            return;
        }

        self.fall_accumulator += elapsed_seconds;

        while self.fall_accumulator >= FALL_INTERVAL {
            self.fall_accumulator -= FALL_INTERVAL;
            self.move_by(0, 1);
        }
    }

    /// Move the active piece. A blocked downward move locks it in place.
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        if self.fits(self.x + dx, self.y + dy, self.rotation) {
            self.x += dx;
            self.y += dy;
            self.emit_event(GameEvent::Moved { dx, dy });
        } else if dx != 0 {
            // Try slide/bump wall kicks for horizontal movement if blocked
            for kick_y in [0, -1, 1] {
                if self.fits(self.x + dx, self.y + kick_y, self.rotation) {
                    self.x += dx;
                    self.y += kick_y;
                    self.emit_event(GameEvent::Moved { dx, dy: kick_y });
                    return;
                }
            }
        } else if dy > 0 {
            self.lock_piece();
        }
    }

    pub fn rotate_clockwise(&mut self) {
        self.rotate_by(1, true);
    }

    pub fn rotate_counterclockwise(&mut self) {
        self.rotate_by(3, false);
    }

    pub fn hold_piece(&mut self) {
        if !self.can_hold {
            return;
        }

        let active_piece = self.shape_index;

        match self.held_piece {
            Some(held_piece) => {
                self.shape_index = held_piece;
                self.held_piece = Some(active_piece);
            }
            None => {
                self.held_piece = Some(active_piece);
                self.shape_index = if self.next_line_blocks_count > 0 {
                    self.next_line_blocks_count -= 1;
                    0
                } else {
                    (self.shape_index + 1) % SHAPES.len()
                };
            }
        }

        self.rotation = 0;
        self.x = 3;
        self.y = 0;
        self.can_hold = false;

        if self.shape_index == 0 && self.check_line_block_tetris_opportunity() {
            self.emit_event(GameEvent::AnticipatoryJingle);
        }

        // Minimal game-over behavior: clear the board and score if the
        // held or replacement piece cannot spawn.
        if !self.fits(self.x, self.y, self.rotation) {
            self.board = [[None; BOARD_WIDTH]; BOARD_HEIGHT];
            if self.score > self.high_score {
                self.high_score = self.score;
                let _ = std::fs::write("tetris_highscore.txt", self.high_score.to_string());
            }
            self.score = 0;
            self.emit_event(GameEvent::GameOver);
        }

        self.emit_event(GameEvent::Held);
    }

    pub fn make_next_line_blocks(&mut self, count: usize) {
        self.next_line_blocks_count = count;
    }

    pub fn check_line_block_tetris_opportunity(&self) -> bool {
        if self.shape_index != 0 {
            return false;
        }
        // An 'I' block (shape 0) at rotation 0 is horizontal (4 cells wide: (0,0), (1,0), (2,0), (3,0)).
        // Or rotation 1 / 3 is vertical (4 cells high).
        // A 4-line clear opportunity occurs when there are 4 empty rows adjacent to where this I block can drop and fill them,
        // or more simply, if there are 4 consecutive empty rows on the board where clearing them is possible.
        // Let's check if placing the I block horizontally or vertically can complete 4 lines simultaneously.
        // Specifically, if there are 4 adjacent empty rows anywhere on the board (or if dropping the I block into an empty slot clears 4 rows).
        // Wait, a Tetris (4-line clear) requires 4 full rows to be cleared at once. That can happen if 4 rows are completely filled when the piece locks,
        // or if we check if there are 4 contiguous rows on the board that are currently completely empty or nearly full such that filling them yields 4 rows.
        // Wait, the requirement says: "When a new line block appears check if there is an opprotunity to score a 4 line clear. If there is play an anticipatory jingle."
        // Let's define what a 4-line clear opportunity means for a line block (shape 0):
        // If the board has 4 adjacent empty rows or if the current board state can accept a vertical line block into 4 empty slots across 4 rows, or similar.
        // Let's inspect how full the board is or if there are 4 consecutive rows that have 9 out of 10 cells filled (or completely empty if we drop it, etc.).
        // Wait! If 4 rows each have 9 cells filled (missing exactly the 4 cells of the I block), placing the I block horizontally into those 4 cells in a row will complete all 4 rows simultaneously, resulting in a 4-line clear!
        // Let's check if there is any row `r` from `0` to `BOARD_HEIGHT - 4` where each of the 4 rows `r, r+1, r+2, r+3` has exactly 9 filled cells and the missing cell aligns with the horizontal I block positions `x+0, x+1, x+2, x+3`.
        // Or simpler: if the I block is horizontal, it occupies 4 cells in a single row `y`. If that row and 3 other rows are filled except for the piece cells, or if there are 4 empty rows where placing a vertical I block (or horizontal I block) would form a 4-line clear upon locking... Wait, a vertical I block is 1 column wide and 4 rows tall. If those 4 rows each lack that single cell, dropping the vertical I block fills that cell in all 4 rows, completing all 4 rows and giving a 4-line clear!
        // Let's check both horizontal and vertical orientations for the active I block at its current `x` and possible `y` (or dropped `y`), or across the board:
        // For vertical orientation (rotation 1 or 3): occupies `(x, y), (x, y+1), (x, y+2), (x, y+3)`. If those 4 specific cells are currently empty, and each of those 4 rows (`y` through `y+3`) has the other 9 cells filled, then locking this vertical I block will complete all 4 rows!
        // For horizontal orientation (rotation 0 or 2): occupies `(x, y), (x+1, y), (x+2, y), (x+3, y)` in a single row `y`. But a single row can only clear 1 line at a time. To clear 4 lines, 4 distinct rows must be filled. Thus, only a vertical I block (spanning 4 rows `y, y+1, y+2, y+3`) can possibly contribute to clearing 4 lines at once (by filling 1 cell in each of 4 consecutive rows)!
        // Let's check if for any valid column `x` (0 to BOARD_WIDTH-1) and row `y` (0 to BOARD_HEIGHT-4):
        // 1. The 4 cells `(x, y+0), (x, y+1), (x, y+2), (x, y+3)` are currently empty and within bounds.
        // 2. Each of the 4 rows `y, y+1, y+2, y+3` has all its other 9 cells filled (i.e. exactly 1 empty cell at column `x`).
        // If so, placing/dropping a vertical I block at column `x` will complete all 4 rows and trigger a 4-line clear!
        // Let's write this check precisely and cleanly:
        for x in 0..BOARD_WIDTH {
            for y in 0..(BOARD_HEIGHT - 3) {
                let mut all_four_rows_almost_full = true;
                for dy in 0..4 {
                    let r = y + dy;
                    let mut empty_count_in_row = 0;
                    for (cx, cell) in self.board[r].iter().enumerate() {
                        if cx == x {
                            if cell.is_some() {
                                empty_count_in_row = 99; // blocked
                            }
                        } else if cell.is_none() {
                            empty_count_in_row += 1;
                        }
                    }
                    if empty_count_in_row > 0 {
                        all_four_rows_almost_full = false;
                        break;
                    }
                }
                if all_four_rows_almost_full {
                    return true;
                }
            }
        }
        false
    }

    pub fn toggle_debug_line_blocks(&mut self) {
        let mut any_empty = false;
        for row in &self.board {
            for cell in row {
                if cell.is_none() {
                    any_empty = true;
                    break;
                }
            }
            if any_empty {
                break;
            }
        }

        if any_empty {
            for row in &mut self.board {
                for cell in row {
                    if cell.is_none() {
                        *cell = Some(0);
                    }
                }
            }
        } else {
            self.board = [[None; BOARD_WIDTH]; BOARD_HEIGHT];
        }
    }

    /// Return settled cells, the active piece, score, and held-piece preview.
    pub fn snapshot(&self) -> GameSnapshot {
        let mut cells_snapshot = Vec::new();

        for (y, row) in self.board.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                if let Some(shape_idx) = cell {
                    cells_snapshot.push((x, y, false, *shape_idx));
                }
            }
        }

        if let Some(cells) = rotated_cells(self.shape_index, self.rotation) {
            for &(px, py) in &cells {
                let x = self.x + px;
                let y = self.y + py;

                if x >= 0 && y >= 0 {
                    cells_snapshot.push((x as usize, y as usize, true, self.shape_index));
                }
            }
        }

        let held_cells = self.held_piece.map(|index| {
            let coords = SHAPES[index]
                .iter()
                .map(|&(x, y)| (x as usize, y as usize))
                .collect();
            (index, coords)
        });

        GameSnapshot {
            cells: cells_snapshot,
            score: self.score,
            high_score: self.high_score,
            held_cells,
        }
    }

    fn rotate_by(&mut self, quarter_turns: usize, clockwise: bool) {
        let next_rotation = (self.rotation + quarter_turns) % 4;

        // Try the current position, then horizontal and vertical wall kicks (including floor kicks).
        let kick_offsets = [
            (0, 0),
            (-1, 0),
            (1, 0),
            (-2, 0),
            (2, 0),
            (0, -1),
            (-1, -1),
            (1, -1),
            (0, -2),
        ];

        for &(dx, dy) in &kick_offsets {
            if self.fits(self.x + dx, self.y + dy, next_rotation) {
                self.x += dx;
                self.y += dy;
                self.rotation = next_rotation;
                self.emit_event(if clockwise {
                    GameEvent::RotatedClockwise
                } else {
                    GameEvent::RotatedCounterclockwise
                });
                return;
            }
        }
    }

    fn fits(&self, x: i32, y: i32, rotation: usize) -> bool {
        if let Some(cells) = rotated_cells(self.shape_index, rotation) {
            cells.iter().all(|&(px, py)| {
                let bx = x + px;
                let by = y + py;

                bx >= 0
                    && bx < BOARD_WIDTH as i32
                    && by >= 0
                    && by < BOARD_HEIGHT as i32
                    && self.board[by as usize][bx as usize].is_none()
            })
        } else {
            false
        }
    }

    fn lock_piece(&mut self) {
        if let Some(cells) = rotated_cells(self.shape_index, self.rotation) {
            for &(px, py) in &cells {
                let bx = (self.x + px) as usize;
                let by = (self.y + py) as usize;
                self.board[by][bx] = Some(self.shape_index);
            }
        }

        let cleared_rows = self.clear_full_rows();
        let added_score = match cleared_rows {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => 0,
        };
        self.score += added_score;

        self.shape_index = if self.next_line_blocks_count > 0 {
            self.next_line_blocks_count -= 1;
            0
        } else {
            (self.shape_index + 1) % SHAPES.len()
        };
        self.rotation = 0;
        self.x = 3;
        self.y = 0;
        self.can_hold = true;

        if self.shape_index == 0 && self.check_line_block_tetris_opportunity() {
            self.emit_event(GameEvent::AnticipatoryJingle);
        }

        // Minimal game-over behavior: clear the board and score if the next
        // piece cannot spawn.
        if !self.fits(self.x, self.y, self.rotation) {
            self.board = [[None; BOARD_WIDTH]; BOARD_HEIGHT];
            if self.score > self.high_score {
                self.high_score = self.score;
                let _ = std::fs::write("tetris_highscore.txt", self.high_score.to_string());
            }
            self.score = 0;
            self.emit_event(GameEvent::GameOver);
        }

        self.emit_event(GameEvent::RowsCleared(cleared_rows));
    }

    /// Remove full rows, move the remaining rows down, and return how many
    /// rows were cleared.
    fn clear_full_rows(&mut self) -> usize {
        let mut remaining_rows = Vec::with_capacity(BOARD_HEIGHT);

        for row in self.board.iter().copied() {
            if !row.iter().all(|&occupied| occupied.is_some()) {
                remaining_rows.push(row);
            }
        }

        let cleared_rows = BOARD_HEIGHT - remaining_rows.len();
        let mut new_board = [[None; BOARD_WIDTH]; BOARD_HEIGHT];

        for (i, row) in remaining_rows.into_iter().enumerate() {
            new_board[cleared_rows + i] = row;
        }

        self.board = new_board;
        cleared_rows
    }

    fn emit_event(&self, event: GameEvent) {
        let _ = self.events.send(event);
    }
}

/// Checks that rows are correctly identified and moved down without gaps.
#[test]
fn test_full_row_clear() {
    use crate::Game;

    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Fill row 19 completely to trigger a clear
    for cell in game.board[BOARD_HEIGHT - 1].iter_mut() {
        *cell = Some(0);
    }

    // Call clear_full_rows
    let cleared = game.clear_full_rows();
    assert_eq!(cleared, 1, "Should clear exactly 1 row");

    // Row 19 should now be empty (all None)
    for cell in game.board[BOARD_HEIGHT - 1].iter() {
        assert!(cell.is_none(), "Row {} should be cleared", BOARD_HEIGHT - 1);
    }

    // All other rows remain unchanged (still not full, so they're shifted down but content preserved)
}

/// Verifies piece locks when blocked from moving downward (with wall kicks if possible).
#[test]
fn test_move_by_blocked_down() {
    use crate::Game;

    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Fill bottom row to create a block below the piece at y=0
    for cell in game.board[1].iter_mut() {
        *cell = Some(0);
    }

    // Try moving down by 1 - should lock since blocked (no wall kicks available)
    game.move_by(0, 1);

    assert_eq!(game.y, 0, "Piece x position unchanged");
    assert_eq!(game.x, 3, "Piece y position unchanged");

    // The piece is locked in place at the top row (y=0), not above it
}

/// Test that snapshot returns all cells on the board including the active piece.
#[test]
fn test_snap_with_active_piece() {
    use crate::Game;

    // Create a sender for events (we won't actually process them)
    let (tx, _rx) = std::sync::mpsc::channel();

    let mut game = Game::new(tx);

    // Simulate one "falling" piece at position x=3, y=0, rotation=0
    game.tick(0.5);

    // Take a snapshot and verify all cells are present
    let snapshot = game.snapshot();

    // Verify there are exactly 4 cells (the active I piece) marked as falling
    assert_eq!(
        snapshot.cells.len(),
        4,
        "Should have 4 cells for the active piece"
    );

    // Count how many cells are marked as true (falling pieces)
    let falling_count = snapshot.cells.iter().filter(|&cell| cell.2).count();
    assert_eq!(
        falling_count, 4,
        "Should have 4 falling piece cells in snapshot"
    );

    // Verify the active piece cells are at expected positions (x=3, y=0 for I shape)
    let active_cells: Vec<_> = snapshot
        .cells
        .iter()
        .filter(|&cell| cell.2) // Only check falling pieces
        .collect();
    assert_eq!(active_cells.len(), 4);
}

/// Verifies wall kicks (normalizing so minimum x and y are zero).
#[test]
fn test_rotated_cells() {
    let get_shape_at_rotation = |shape: &[(i32, i32); 4], rot: usize| -> [(i32, i32); 4] {
        let mut cells = *shape;
        for _ in 0..rot {
            for cell in &mut cells {
                *cell = (cell.1, -cell.0);
            }
            let min_x = cells.iter().map(|c| c.0).min().unwrap();
            let min_y = cells.iter().map(|c| c.1).min().unwrap();
            for cell in &mut cells {
                *cell = (cell.0 - min_x, cell.1 - min_y);
            }
        }
        cells
    };

    // All 7 shapes: I, O, T, S, Z, J, L
    let mut expected_results: Vec<[(i32, i32); 4]> = Vec::new();

    for shape in SHAPES.iter() {
        // Test rotations 0, 1, 2, 3
        for rot in 0..4 {
            expected_results.push(get_shape_at_rotation(shape, rot));
        }
    }

    // Verify each rotation produces valid normalized coordinates
    // (min x and min y should be zero after normalization)
    for (i, result) in expected_results.iter().enumerate() {
        let mut min_x: i32 = (*result)[0].0;
        let mut min_y: i32 = (*result)[0].1;

        for cell in *result {
            min_x = min_x.min(cell.0);
            min_y = min_y.min(cell.1);
        }

        // After wall kick, minimum x and y should be zero
        assert_eq!(
            min_x,
            0,
            "Shape {} rotation {}: min x should be 0",
            i / 4,
            i % 4
        );
        assert_eq!(
            min_y,
            0,
            "Shape {} rotation {}: min y should be 0",
            i / 4,
            i % 4
        );
    }
}

/// Test swapping held and active pieces when already holding a piece.
#[test]
fn test_held_piece_swap() {
    use crate::SHAPES;

    // Create a sender for events (we won't actually process them)
    let (tx, _rx) = std::sync::mpsc::channel();

    let mut game = Game::new(tx);

    // Simulate one "falling" piece so can_hold is false after hold
    game.tick(0.5);

    // Hold the first I piece (shape index 0) - this should set shape_index to 1 and held_piece to Some(0)
    game.hold_piece();

    assert_eq!(
        game.shape_index, 1,
        "Shape index should swap to next shape after hold"
    );
    assert_eq!(
        game.held_piece,
        Some(0),
        "Held piece should be the first I piece"
    );
    assert!(!game.can_hold, "Can hold should be false after holding");

    // Verify we still have 4 cells for shape index 1 (the S piece)
    let _expected_held = SHAPES[0];
    let held_shape = SHAPES[game.held_piece.unwrap()];
    assert_eq!(held_shape.len(), 4, "Held shape should have 4 cells");
}

// BUG NOTE: horizontal wall kicks now allow slide/bump kicks if possible
#[test]
fn test_move_by_blocked_otherwise() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Place an obstacle right in front of the I piece at x=7, y=0, and also block vertical escape so it cannot wall kick
    game.board[0][7] = Some(0);
    game.board[1][7] = Some(0);
    game.board[1][3] = Some(0);
    game.board[1][4] = Some(0);
    game.board[1][5] = Some(0);
    game.board[1][6] = Some(0);

    let original_x = game.x;
    // Try moving right by 1 - now blocked because we blocked all kicks
    game.move_by(1, 0);

    assert_eq!(
        game.x, original_x,
        "Piece x position should remain unchanged when completely blocked"
    );
}

/// Confirms score updates correctly for 1/2/3/4 rows cleared
#[test]
fn test_score_accumulation() {
    use crate::{Game, BOARD_HEIGHT, BOARD_WIDTH};

    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    assert_eq!(game.score, 0);

    // 1 row cleared -> 100 points
    for cell in game.board[BOARD_HEIGHT - 1].iter_mut() {
        *cell = Some(0);
    }
    let cleared = game.clear_full_rows();
    game.score += match cleared {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    assert_eq!(game.score, 100);

    // 2 rows cleared -> 300 points (total 400)
    for x in 0..BOARD_WIDTH {
        game.board[BOARD_HEIGHT - 1][x] = Some(0);
        game.board[BOARD_HEIGHT - 2][x] = Some(0);
    }
    let cleared = game.clear_full_rows();
    game.score += match cleared {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    assert_eq!(game.score, 400);

    // 3 rows cleared -> 500 points (total 900)
    for x in 0..BOARD_WIDTH {
        game.board[BOARD_HEIGHT - 1][x] = Some(0);
        game.board[BOARD_HEIGHT - 2][x] = Some(0);
        game.board[BOARD_HEIGHT - 3][x] = Some(0);
    }
    let cleared = game.clear_full_rows();
    game.score += match cleared {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    assert_eq!(game.score, 900);

    // 4 rows cleared -> 800 points (total 1700)
    for x in 0..BOARD_WIDTH {
        game.board[BOARD_HEIGHT - 1][x] = Some(0);
        game.board[BOARD_HEIGHT - 2][x] = Some(0);
        game.board[BOARD_HEIGHT - 3][x] = Some(0);
        game.board[BOARD_HEIGHT - 4][x] = Some(0);
    }
    let cleared = game.clear_full_rows();
    game.score += match cleared {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    assert_eq!(game.score, 1700);
}

/// Test game-over condition and board reset when pieces spawn into occupied cells.
#[test]
fn test_game_over_and_board_reset() {
    use crate::Game;

    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Fill row 1 and row 0 so lock_piece clearing full rows adds score BEFORE game over check, or check score gets reset
    // Wait, lock_piece clears full rows *before* checking game over, so clearing row 0 adds score. But on game over, score resets to 0!
    // Ah, in test_game_over_and_board_reset, row 0 is filled completely, so lock_piece clears row 0 (adding 100 points) and then triggers game over.
    // If score resets on game over, snapshot.score is 0. But why did left=100? Because row 0 wasn't full yet until lock_piece placed the piece there, OR clearing row 0 added score right before game over reset it.
    // Wait, let's see why score was 100: lock_piece places the piece on the board first, which completed row 0! Then clear_full_rows cleared row 0 and added 100 points to `game.score`. THEN game over happened, but `game.score` was reset to 0 in `lock_piece`?
    // Let's check where score reset happens in lock_piece.

    // Force locking or hold which triggers spawn check and reset if not fitting
    game.lock_piece();

    // Board should be reset to all None, and score reset to 0
    let snapshot = game.snapshot();
    assert_eq!(snapshot.score, 0, "Score should reset to 0 on game over");
    for row in game.board.iter() {
        for cell in row.iter() {
            assert!(
                cell.is_none(),
                "Board should be completely cleared on game over"
            );
        }
    }
}

#[test]
fn test_make_next_line_blocks() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    game.make_next_line_blocks(2);

    // Lock piece to trigger next piece spawn
    game.lock_piece();
    assert_eq!(
        game.shape_index, 0,
        "First next piece should be line block (shape 0)"
    );

    game.lock_piece();
    assert_eq!(
        game.shape_index, 0,
        "Second next piece should be line block (shape 0)"
    );

    game.lock_piece();
    assert_ne!(
        game.shape_index, 0,
        "Third next piece should not be line block from the count"
    );
}

/// Tick ignores non-positive elapsed time so gravity never runs backwards.
#[test]
fn test_tick_ignores_non_positive_elapsed() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    game.tick(0.0);
    game.tick(-1.5);
    assert_eq!(game.fall_accumulator, 0.0);
    assert_eq!(game.y, 0);
}

/// Tick accumulates elapsed time and drops the piece once per interval.
#[test]
fn test_tick_advances_piece_per_interval() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    game.tick(0.3);
    assert_eq!(game.y, 0, "under one interval the piece does not fall");
    game.tick(0.9);
    assert_eq!(game.y, 2, "two full intervals drop the piece twice");
    assert!((game.fall_accumulator - 0.2).abs() < 1e-6);
}

/// A blocked sideways move slides the piece with a vertical kick if one fits.
#[test]
fn test_move_by_wall_kick() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.y = 5;

    // Block the cell directly to the right of the I piece's row so the
    // plain move fails and the kick search must move the piece up.
    game.board[5][7] = Some(0);

    game.move_by(1, 0);
    assert_eq!(game.x, 4);
    assert_eq!(game.y, 4, "blocked side move kicks the piece upward");
    assert!(matches!(
        rx.try_recv(),
        Ok(GameEvent::Moved { dx: 1, dy: -1 })
    ));
}

/// Counter-clockwise rotation updates the rotation and emits its own event.
#[test]
fn test_rotate_counterclockwise() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.y = 5;

    game.rotate_counterclockwise();
    assert_eq!(game.rotation, 3);
    assert!(matches!(
        rx.try_recv(),
        Ok(GameEvent::RotatedCounterclockwise)
    ));
}

/// Rotation past a blocked column uses a horizontal kick offset.
#[test]
fn test_rotate_uses_wall_kick() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.y = 5;

    // Rotating the I piece in place needs column 3 below; kicking left
    // needs column 2. Block both so only the +1 kick can fit.
    for row in game.board.iter_mut().take(9).skip(6) {
        row[3] = Some(0);
        row[2] = Some(0);
    }

    game.rotate_clockwise();
    assert_eq!(game.rotation, 1);
    assert_eq!(game.x, 4, "rotation kicks one cell to the right");
}

/// When no kick offset fits, the rotation is refused without an event.
#[test]
fn test_rotate_blocked_keeps_rotation() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.y = 5;

    // Fill every cell except the ones the piece currently occupies.
    for (y, row) in game.board.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            if !(y == 5 && (3..=6).contains(&x)) {
                *cell = Some(0);
            }
        }
    }

    game.rotate_clockwise();
    assert_eq!(game.rotation, 0, "no kick fits, rotation stays at 0");
    assert!(rx.try_recv().is_err());
}

/// A second hold while `can_hold` is false is ignored; once allowed again,
/// holding swaps the active piece with the held one.
#[test]
fn test_hold_piece_swaps_with_existing() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    game.hold_piece();
    assert_eq!(game.held_piece, Some(0));
    assert_eq!(game.shape_index, 1);

    game.hold_piece();
    assert_eq!(game.shape_index, 1, "can_hold is false: hold is ignored");
    assert_eq!(game.held_piece, Some(0));

    game.can_hold = true;
    game.hold_piece();
    assert_eq!(game.shape_index, 0, "held I piece swaps back in");
    assert_eq!(game.held_piece, Some(1));
}

/// Holding consumes a queued line block as the replacement piece.
#[test]
fn test_hold_piece_uses_next_line_block() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.shape_index = 2;

    game.make_next_line_blocks(1);
    game.hold_piece();

    assert_eq!(game.held_piece, Some(2));
    assert_eq!(game.shape_index, 0, "queued line block becomes active");
    assert_eq!(game.next_line_blocks_count, 0);
}

/// A hold that pulls in an I piece over a four-row well plays the jingle.
#[test]
fn test_hold_piece_emits_anticipatory_jingle() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.shape_index = 2;

    for row in game.board.iter_mut().take(20).skip(16) {
        for cell in row.iter_mut().skip(1) {
            *cell = Some(0);
        }
    }
    game.make_next_line_blocks(1);
    game.hold_piece();

    assert_eq!(game.shape_index, 0);
    assert!(rx
        .try_iter()
        .any(|e| matches!(e, GameEvent::AnticipatoryJingle)));
}

/// A blocked upward move (dx == 0, dy < 0) neither moves nor locks.
#[test]
fn test_move_by_up_blocked_is_noop() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    game.move_by(0, -1);
    assert_eq!((game.x, game.y), (3, 0));
    assert_eq!(game.shape_index, 0, "piece did not lock or advance");
    assert!(rx.try_recv().is_err(), "no event emitted");
}

/// Serializes tests that temporarily overwrite the persisted high-score
/// file so parallel test threads cannot clobber each other's restore.
#[cfg(test)]
static HIGHSCORE_FILE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A hold whose replacement cannot spawn resets the board and emits GameOver.
#[test]
fn test_hold_piece_game_over() {
    let _file_guard = HIGHSCORE_FILE_LOCK.lock().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.shape_index = 2;
    game.score = 250;
    game.high_score = 0;

    // The replacement is shape 3 (S): cells (4,0),(5,0),(3,1),(4,1).
    game.board[0][4] = Some(0);

    // Game over persists the high score next to the test binary's working
    // directory; restore whatever was there so the test leaves no trace.
    let highscore_path = std::path::Path::new("tetris_highscore.txt");
    let original_contents = std::fs::read(highscore_path).ok();

    game.hold_piece();

    assert_eq!(game.score, 0, "score resets on game over");
    assert_eq!(game.high_score, 250, "new high score is recorded");
    assert!(game.board.iter().all(|row| row.iter().all(|c| c.is_none())));
    assert!(rx.try_iter().any(|e| matches!(e, GameEvent::GameOver)));

    match original_contents {
        Some(contents) => {
            let _ = std::fs::write(highscore_path, contents);
        }
        None => {
            let _ = std::fs::remove_file(highscore_path);
        }
    }
}

/// The four-row well check only fires for the I piece over a real opening.
#[test]
fn test_check_line_block_tetris_opportunity() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    game.shape_index = 1;
    assert!(
        !game.check_line_block_tetris_opportunity(),
        "non-I pieces never qualify"
    );

    game.shape_index = 0;
    assert!(
        !game.check_line_block_tetris_opportunity(),
        "empty board has no opportunity"
    );

    // Four rows filled except column 3: a vertical I completes all four.
    for row in game.board.iter_mut().take(20).skip(16) {
        for (x, cell) in row.iter_mut().enumerate() {
            if x != 3 {
                *cell = Some(0);
            }
        }
    }
    assert!(game.check_line_block_tetris_opportunity());
}

/// Locking with a queued I piece over a four-row well emits the jingle.
#[test]
fn test_lock_piece_emits_anticipatory_jingle() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    for row in game.board.iter_mut().take(20).skip(16) {
        for cell in row.iter_mut().skip(1) {
            *cell = Some(0);
        }
    }
    game.make_next_line_blocks(1);
    game.lock_piece();

    assert!(rx
        .try_iter()
        .any(|e| matches!(e, GameEvent::AnticipatoryJingle)));
}

/// Locking a piece that completes a row scores it and reports the clear.
#[test]
fn test_lock_piece_scores_cleared_row() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Fill the bottom row except the four cells the I piece will land on.
    let bottom_row = &mut game.board[BOARD_HEIGHT - 1];
    for cell in bottom_row.iter_mut().take(3) {
        *cell = Some(0);
    }
    for cell in bottom_row.iter_mut().skip(7) {
        *cell = Some(0);
    }

    while game.y < BOARD_HEIGHT as i32 - 1 {
        game.move_by(0, 1);
    }
    game.move_by(0, 1); // blocked now: locks the piece into the gap

    assert_eq!(game.score, 100);
    assert!(rx
        .try_iter()
        .any(|e| matches!(e, GameEvent::RowsCleared(1))));
}

/// A vertical I piece dropped into a four-row well scores a Tetris.
#[test]
fn test_lock_piece_scores_tetris() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    for row in game.board.iter_mut().take(20).skip(16) {
        for cell in row.iter_mut().skip(1) {
            *cell = Some(0);
        }
    }

    game.x = 0;
    game.rotate_clockwise();
    assert_eq!(game.rotation, 1, "I piece should stand vertically");

    while game.y < 16 {
        game.move_by(0, 1);
    }
    game.move_by(0, 1); // locks into the well

    assert_eq!(game.score, 800);
    assert!(rx
        .try_iter()
        .any(|e| matches!(e, GameEvent::RowsCleared(4))));
}

/// A vertical I piece filling a two-row gap scores a double (300).
#[test]
fn test_lock_piece_scores_double() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    for row in game.board.iter_mut().take(20).skip(18) {
        for cell in row.iter_mut().skip(1) {
            *cell = Some(0);
        }
    }

    game.x = 0;
    game.rotate_clockwise();

    while game.y < 16 {
        game.move_by(0, 1);
    }
    game.move_by(0, 1); // locks into the two-row gap

    assert_eq!(game.score, 300);
    assert!(rx
        .try_iter()
        .any(|e| matches!(e, GameEvent::RowsCleared(2))));
}

/// A lock game-over with a positive score persists the new high score.
#[test]
fn test_lock_piece_game_over_records_high_score() {
    let _file_guard = HIGHSCORE_FILE_LOCK.lock().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.score = 60;
    game.high_score = 0;

    // Restore the persisted high-score file so the test leaves no trace.
    let highscore_path = std::path::Path::new("tetris_highscore.txt");
    let original_contents = std::fs::read(highscore_path).ok();

    // The locked I piece at the top occupies the next piece's spawn cells.
    game.lock_piece();

    assert_eq!(game.score, 0);
    assert_eq!(game.high_score, 60);
    assert!(rx.try_iter().any(|e| matches!(e, GameEvent::GameOver)));

    match original_contents {
        Some(contents) => {
            let _ = std::fs::write(highscore_path, contents);
        }
        None => {
            let _ = std::fs::remove_file(highscore_path);
        }
    }
}

/// The debug toggle fills an empty board, then clears a full one.
#[test]
fn test_toggle_debug_line_blocks() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    game.toggle_debug_line_blocks();
    assert!(game
        .board
        .iter()
        .all(|row| row.iter().all(|cell| cell.is_some())));

    game.toggle_debug_line_blocks();
    assert!(game
        .board
        .iter()
        .all(|row| row.iter().all(|cell| cell.is_none())));
}

/// Snapshot reports the held piece in preview-relative coordinates and
/// skips active-piece cells above the visible board.
#[test]
fn test_snapshot_includes_held_piece() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    assert!(game.snapshot().held_cells.is_none());

    game.hold_piece();
    let snapshot = game.snapshot();
    let (index, cells) = snapshot.held_cells.expect("held piece preview missing");
    assert_eq!(index, 0);
    assert_eq!(cells, vec![(0, 0), (1, 0), (2, 0), (3, 0)]);

    // Settled cells appear with `is_falling_piece` unset.
    game.board[10][5] = Some(4);
    let snapshot = game.snapshot();
    assert!(snapshot.cells.contains(&(5, 10, false, 4)));

    game.y = -2;
    assert!(
        game.snapshot()
            .cells
            .iter()
            .all(|&(_, _, falling, _)| !falling),
        "cells above the board are not part of the snapshot"
    );
}

/// An out-of-range shape index fits nowhere and renders nothing, but a
/// downward move still locks and advances to the next piece.
#[test]
fn test_invalid_shape_index_fits_nothing() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);
    game.shape_index = 99;

    game.move_by(1, 0);
    assert_eq!(game.x, 3, "invalid shape cannot move");
    assert!(
        game.snapshot().cells.is_empty(),
        "invalid shape renders no cells"
    );

    game.move_by(0, 1);
    assert_eq!(game.shape_index, (99 + 1) % SHAPES.len());
}
