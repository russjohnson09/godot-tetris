use std::sync::mpsc::Sender;

pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;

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
}

#[derive(Debug)]
pub enum GameEvent {
    StateChanged(GameSnapshot),
}

pub struct Game {
    board: [[bool; BOARD_WIDTH]; BOARD_HEIGHT],
    shape_index: usize,
    x: i32,
    y: i32,
    events: Sender<GameEvent>,
}

impl Game {
    pub fn new(events: Sender<GameEvent>) -> Self {
        let mut game = Self {
            board: [[false; BOARD_WIDTH]; BOARD_HEIGHT],
            shape_index: 0,
            x: 3,
            y: 0,
            events,
        };

        game.emit_state();
        game
    }

    /// Move the active piece. A blocked downward move locks it in place.
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        if self.fits(self.x + dx, self.y + dy) {
            self.x += dx;
            self.y += dy;
            self.emit_state();
        } else if dy > 0 {
            self.lock_piece();
        }
    }

    /// Return the current board and active piece as renderable cells.
    pub fn snapshot(&self) -> GameSnapshot {
        let mut cells = Vec::new();

        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                if self.board[y][x] {
                    cells.push((x, y, false));
                }
            }
        }

        for &(px, py) in &SHAPES[self.shape_index] {
            let x = self.x + px;
            let y = self.y + py;

            if x >= 0 && y >= 0 {
                cells.push((x as usize, y as usize, true));
            }
        }

        GameSnapshot { cells }
    }

    fn fits(&self, x: i32, y: i32) -> bool {
        SHAPES[self.shape_index].iter().all(|&(px, py)| {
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
        for &(px, py) in &SHAPES[self.shape_index] {
            let bx = (self.x + px) as usize;
            let by = (self.y + py) as usize;
            self.board[by][bx] = true;
        }

        self.clear_full_rows();

        self.shape_index = (self.shape_index + 1) % SHAPES.len();
        self.x = 3;
        self.y = 0;

        // Minimal game-over behavior: reset the board if a new piece
        // cannot spawn. A fuller game could emit a GameOver event here.
        if !self.fits(self.x, self.y) {
            self.board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
        }

        self.emit_state();
    }

    fn clear_full_rows(&mut self) {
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
    }

    fn emit_state(&self) {
        let _ = self.events.send(GameEvent::StateChanged(self.snapshot()));
    }
}
