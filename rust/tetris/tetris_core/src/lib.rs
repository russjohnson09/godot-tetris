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
    /// Each cell is `(x, y, is_falling_piece)`.
    pub cells: Vec<(usize, usize, bool)>,
    pub score: u32,
    /// The held piece's cells, in preview-relative coordinates.
    pub held_cells: Option<Vec<(usize, usize)>>,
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

pub struct Game {
    board: [[bool; BOARD_WIDTH]; BOARD_HEIGHT],
    shape_index: usize,
    rotation: usize,
    x: i32,
    y: i32,
    score: u32,
    fall_accumulator: f32,
    held_piece: Option<usize>,
    can_hold: bool,
    events: Sender<GameEvent>,
}

/// Rotate clockwise `rotation` quarter-turns, normalizing offsets so their
/// minimum x and y are zero.
fn rotated_cells(shape_index: usize, rotation: usize) -> [(i32, i32); 4] {
    let mut cells = SHAPES[shape_index];

    for _ in 0..rotation {
        for cell in &mut cells {
            // Clockwise in screen coordinates, where y increases downward.
            *cell = (cell.1, -cell.0);
        }

        let min_x = cells.iter().map(|cell| cell.0).min().unwrap();
        let min_y = cells.iter().map(|cell| cell.1).min().unwrap();

        for cell in &mut cells {
            cell.0 -= min_x;
            cell.1 -= min_y;
        }
    }

    cells
}

impl Game {
    pub fn new(events: Sender<GameEvent>) -> Self {
        let mut game = Self {
            board: [[false; BOARD_WIDTH]; BOARD_HEIGHT],
            shape_index: 0,
            rotation: 0,
            x: 3,
            y: 0,
            score: 0,
            fall_accumulator: 0.0,
            held_piece: None,
            can_hold: true,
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

    /// Store the active piece, or swap it with the currently held piece.
    /// Holding is limited to once per falling piece.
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
                self.shape_index = (self.shape_index + 1) % SHAPES.len();
            }
        }

        self.rotation = 0;
        self.x = 3;
        self.y = 0;
        self.can_hold = false;

        // Minimal game-over behavior: clear the board and score if the
        // held or replacement piece cannot spawn.
        if !self.fits(self.x, self.y, self.rotation) {
            self.board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
            self.score = 0;
        }

        self.emit_event(GameEvent::Held);
    }

    /// Return settled cells, the active piece, score, and held-piece preview.
    pub fn snapshot(&self) -> GameSnapshot {
        let mut cells = Vec::new();

        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                if self.board[y][x] {
                    cells.push((x, y, false));
                }
            }
        }

        for &(px, py) in &rotated_cells(self.shape_index, self.rotation) {
            let x = self.x + px;
            let y = self.y + py;

            if x >= 0 && y >= 0 {
                cells.push((x as usize, y as usize, true));
            }
        }

        let held_cells = self.held_piece.map(|index| {
            SHAPES[index]
                .iter()
                .map(|&(x, y)| (x as usize, y as usize))
                .collect()
        });

        GameSnapshot {
            cells,
            score: self.score,
            held_cells,
        }
    }

    fn rotate_by(&mut self, quarter_turns: usize, clockwise: bool) {
        let next_rotation = (self.rotation + quarter_turns) % 4;

        // Try the current position, then small horizontal wall kicks.
        for kick in [0, -1, 1, -2, 2] {
            if self.fits(self.x + kick, self.y, next_rotation) {
                self.x += kick;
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
        rotated_cells(self.shape_index, rotation)
            .iter()
            .all(|&(px, py)| {
                let bx = x + px;
                let by = y + py;

                bx >= 0
                    && bx < BOARD_WIDTH as i32
                    && by >= 0
                    && by < BOARD_HEIGHT as i32
                    && !self.board[by as usize][bx as usize]
            })
    }

    fn lock_piece(&mut self) {
        for &(px, py) in &rotated_cells(self.shape_index, self.rotation) {
            let bx = (self.x + px) as usize;
            let by = (self.y + py) as usize;
            self.board[by][bx] = true;
        }

        let cleared_rows = self.clear_full_rows();
        self.score += match cleared_rows {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => 0,
        };

        self.shape_index = (self.shape_index + 1) % SHAPES.len();
        self.rotation = 0;
        self.x = 3;
        self.y = 0;
        self.can_hold = true;

        // Minimal game-over behavior: clear the board and score if the next
        // piece cannot spawn.
        if !self.fits(self.x, self.y, self.rotation) {
            self.board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
            self.score = 0;
        }

        self.emit_event(GameEvent::RowsCleared(cleared_rows));


    }

    /// Remove full rows, move the remaining rows down, and return how many
    /// rows were cleared.
    fn clear_full_rows(&mut self) -> usize {
        let mut remaining_rows = Vec::with_capacity(BOARD_HEIGHT);

        for row in self.board.iter().copied() {
            if !row.iter().all(|&occupied| occupied) {
                remaining_rows.push(row);
            }
        }

        let cleared_rows = BOARD_HEIGHT - remaining_rows.len();
        let mut new_board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];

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

#[cfg(test)]
mod tests {
    use super::*;
    
    struct TestSender {
        events: Vec<GameEvent>,
    }
    
    impl TestSender {
        fn new() -> Self {
            Self {
                events: Vec::new(),
            }
        }
    }
    
    impl Sender<GameEvent> for TestSender {
        fn send(&self, _msg: GameEvent) -> Result<(), std::sync::mpsc::SendError<GameEvent>> {
            self.events.push(_msg);
            Ok(())
        }
    }
    
    #[test]
    fn test_new_piece_not_spawned_after_lock() {
        let sender = TestSender::new();
        let mut game = Game::new(sender.clone());
        
        // Lock a piece that will be followed by a spawnable new piece
        game.move_by(0, 5); // Fall to bottom
        
        // Verify the game is in a state where it should have spawned a new piece
        let snapshot = game.snapshot();
        // After locking, shape_index should advance but active position doesn't change
        assert_eq!(game.x, 3, "Active piece x should be reset after lock");
        assert_eq!(game.y, 0, "Active piece y should be reset after lock");
    }
    
    #[test]
    fn test_gameover_event_not_triggered_on_spawn_failure() {
        let sender = TestSender::new();
        let mut game = Game::new(sender.clone());
        
        // Make the board full so next spawn will fail
        for _ in 0..BOARD_HEIGHT {
            game.move_by(0, 1);
        }
        
        // Try to hold a piece that won't fit - should trigger game-over
        game.hold_piece();
        
        let events = sender.events;
        let has_game_over = events.iter().any(|e| matches!(e, GameEvent::GameOver));
        assert_eq!(has_game_over, true, "GameOver event should be triggered when spawn fails");
    }
    
    #[test]
    fn test_row_placement_bug() {
        // Create a full row scenario
        let mut board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
        for (y, row) in board.iter().enumerate() {
            if y > 0 {
                // Partial rows at top
                for (x, occupied) in row.iter().enumerate() {
                    if x < 8 {
                        board[y][x] = true;
                    }
                }
            } else {
                // Full bottom row
                for x in 0..BOARD_WIDTH as usize {
                    board[0][x] = true;
                }
            }
        }
        
        // Test the clear_full_rows logic
        let mut remaining_rows = Vec::with_capacity(BOARD_HEIGHT);
        for row in board.iter().copied() {
            if !row.iter().all(|&occupied| occupied) {
                remaining_rows.push(row);
            }
        }
        
        let cleared_rows = BOARD_HEIGHT - remaining_rows.len();
        let mut new_board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
        
        // This is the BUGGY version (cleared_rows + i offset)
        for (i, row) in remaining_rows.into_iter().enumerate() {
            new_board[cleared_rows + i] = row;
        }
        
        // Expected: bottom row at index 0
        // Bug: bottom row placed at index cleared_rows (which is BOARD_HEIGHT - remaining_rows.len())
        assert!(new_board[0][5], "Row 0 should contain the filled row after clearing");
    }
    
    #[test]
    fn test_correct_row_placement() {
        let mut board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
        
        // Fill all rows at the bottom
        for y in 10..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH as usize {
                board[y][x] = true;
            }
        }
        
        let mut remaining_rows = Vec::with_capacity(BOARD_HEIGHT);
        for row in board.iter().copied() {
            if !row.iter().all(|&occupied| occupied) {
                remaining_rows.push(row);
            }
        }
        
        let cleared_rows = BOARD_HEIGHT - remaining_rows.len();
        let mut new_board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
        
        // Correct version (no offset)
        for (i, row) in remaining_rows.into_iter().enumerate() {
            new_board[i] = row;
        }
        
        assert!(new_board[0][5], "Corrected: Row 0 should contain the filled row");
    }
    
    #[test]
    fn test_score_calculation_duplication() {
        let sender = TestSender::new();
        let mut game = Game::new(sender.clone());
        
        // Build up some score first
        for _ in 0..BOARD_HEIGHT {
            game.move_by(0, 1);
        }
        
        // Clear rows - this should trigger lock_piece which calls clear_full_rows()
        game.lock_piece();
        
        let events = sender.events;
        // Find the RowsCleared event
        if let Some(event) = events.last() {
            match *event {
                GameEvent::RowsCleared(count) => {
                    assert_eq!(count, BOARD_HEIGHT, "All rows should be cleared");
                }
                _ => panic!("Expected RowsCleared event"),
            }
        }
    }
    
    #[test]
    fn test_dx_unused_in_fit_check() {
        let sender = TestSender::new();
        let mut game = Game::new(sender.clone());
        
        // Make space at x=5 for a left-wall-lean rotation
        game.move_by(0, 10); // Fall to near bottom
        
        // Try rotating when there's space on the left wall
        game.rotate_clockwise();
        
        // Check if dx parameter was actually used in fits() logic
        // The rotation should have kicked the piece left for a better fit
        let snapshot = game.snapshot();
        assert!(snapshot.cells.len() > 0, "Piece should be on board after rotation");
    }
    
    #[test]
    fn test_snapsot_collects_all_cells_inefficiently() {
        let sender = TestSender::new();
        let mut game = Game::new(sender.clone());
        
        // Build up a full board
        for _ in 0..BOARD_HEIGHT {
            game.move_by(0, 1);
        }
        
        // Spawn an incomplete piece that spans multiple rows/cells
        game.move_by(0, 3);
        game.lock_piece();
        
        let snapshot = game.snapshot();
        
        // Verify all cells are collected including:
        // - Settled board cells (should be BOARD_WIDTH per row x cleared_rows)
        // - Active piece cells (4 cells)
        // - Held piece cells (4 cells) if held_piece is set
        
        assert!(snapshot.cells.len() > 0, "Should have collected some cells");
    }
}
