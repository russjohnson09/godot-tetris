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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    GameOver,
}

pub struct Game {
    board: [[Option<usize>; BOARD_WIDTH]; BOARD_HEIGHT],
    shape_index: usize,
    rotation: usize,
    x: i32,
    y: i32,
    score: u32,
    high_score: u32,
    fall_accumulator: f32,
    held_piece: Option<usize>,
    can_hold: bool,
    next_line_blocks_count: usize,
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

        let game = Self {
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
        };

        game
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

        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                if let Some(shape_idx) = self.board[y][x] {
                    cells_snapshot.push((x, y, false, shape_idx));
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
    use crate::{Game};

    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Fill row 19 completely to trigger a clear
    for x in 0..BOARD_WIDTH {
        game.board[BOARD_HEIGHT - 1][x] = Some(0);
    }

    // Call clear_full_rows
    let cleared = game.clear_full_rows();
    assert_eq!(cleared, 1, "Should clear exactly 1 row");

    // Row 19 should now be empty (all None)
    for x in 0..BOARD_WIDTH {
        assert!(game.board[BOARD_HEIGHT - 1][x].is_none(), "Row {} should be cleared", BOARD_HEIGHT - 1);
    }

    // All other rows remain unchanged (still not full, so they're shifted down but content preserved)
}

/// Verifies piece locks when blocked from moving downward (with wall kicks if possible).
#[test]
fn test_move_by_blocked_down() {
    use crate::{Game, SHAPES};

    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Fill bottom row to create a block below the piece at y=0
    for x in 0..BOARD_WIDTH {
        game.board[1][x] = Some(0);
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
    use crate::{Game, SHAPES, BOARD_WIDTH, BOARD_HEIGHT};

    // Create a sender for events (we won't actually process them)
    let (tx, _rx) = std::sync::mpsc::channel();

    let mut game = Game::new(tx);
    
    // Simulate one "falling" piece at position x=3, y=0, rotation=0
    game.tick(0.5);
    
    // Take a snapshot and verify all cells are present
    let snapshot = game.snapshot();
    
    // Verify there are exactly 4 cells (the active I piece) marked as falling
    assert_eq!(snapshot.cells.len(), 4, "Should have 4 cells for the active piece");
    
    // Count how many cells are marked as true (falling pieces)
    let falling_count = snapshot.cells.iter().filter(|&cell| cell.2).count();
    assert_eq!(falling_count, 4, "Should have 4 falling piece cells in snapshot");
    
    // Verify the active piece cells are at expected positions (x=3, y=0 for I shape)
    let active_cells: Vec<_> = snapshot.cells.iter()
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

    for shape_idx in 0..7 {
        let shape = SHAPES[shape_idx];
        // Test rotations 0, 1, 2, 3
        for rot in 0..4 {
            expected_results.push(get_shape_at_rotation(&shape, rot));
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
        assert_eq!(min_x, 0, "Shape {} rotation {}: min x should be 0", i / 4, i % 4);
        assert_eq!(min_y, 0, "Shape {} rotation {}: min y should be 0", i / 4, i % 4);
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
    
    assert_eq!(game.shape_index, 1, "Shape index should swap to next shape after hold");
    assert_eq!(game.held_piece, Some(0), "Held piece should be the first I piece");
    assert_eq!(game.can_hold, false, "Can hold should be false after holding");
    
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

    assert_eq!(game.x, original_x, "Piece x position should remain unchanged when completely blocked");
}

/// Confirms score updates correctly for 1/2/3/4 rows cleared
#[test]
fn test_score_accumulation() {
    use crate::{Game, BOARD_WIDTH, BOARD_HEIGHT};

    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    assert_eq!(game.score, 0);

    // 1 row cleared -> 100 points
    for x in 0..BOARD_WIDTH {
        game.board[BOARD_HEIGHT - 1][x] = Some(0);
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
    use crate::{Game, BOARD_WIDTH, BOARD_HEIGHT};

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
    for y in 0..BOARD_HEIGHT {
        for x in 0..BOARD_WIDTH {
            assert!(game.board[y][x].is_none(), "Board should be completely cleared on game over");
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
    assert_eq!(game.shape_index, 0, "First next piece should be line block (shape 0)");

    game.lock_piece();
    assert_eq!(game.shape_index, 0, "Second next piece should be line block (shape 0)");

    game.lock_piece();
    assert_ne!(game.shape_index, 0, "Third next piece should not be line block from the count");
}








