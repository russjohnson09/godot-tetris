use std::sync::mpsc::Sender;

const BOARD_WIDTH: i32 = 10;
const BOARD_HEIGHT: i32 = 20;

#[derive(Clone, Copy, Debug)]
pub struct PiecePosition {
    pub blocks: [(i32, i32); 4],
}

#[derive(Debug)]
pub enum GameEvent {
    PieceMoved(PiecePosition),
}

pub struct Game {
    x: i32,
    y: i32,
    events: Sender<GameEvent>,
}

impl Game {
    pub fn new(events: Sender<GameEvent>) -> Self {
        let game = Self { x: 3, y: 0, events };
        game.emit_position();
        game
    }

    pub fn position(&self) -> PiecePosition {
        // A simple square tetromino, represented by four cells.
        PiecePosition {
            blocks: [
                (self.x, self.y),
                (self.x + 1, self.y),
                (self.x, self.y + 1),
                (self.x + 1, self.y + 1),
            ],
        }
    }

    pub fn move_by(&mut self, dx: i32, dy: i32) {
        let next_x = self.x + dx;
        let next_y = self.y + dy;

        if self.fits_at(next_x, next_y) {
            self.x = next_x;
            self.y = next_y;
            self.emit_position();
        } else if dy > 0 {
            // Start a fresh falling piece when it reaches the bottom.
            self.x = 3;
            self.y = 0;
            self.emit_position();
        }
    }

    fn fits_at(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && x + 1 < BOARD_WIDTH
            && y + 1 < BOARD_HEIGHT
    }

    fn emit_position(&self) {
        let _ = self.events.send(GameEvent::PieceMoved(self.position()));
    }
}
