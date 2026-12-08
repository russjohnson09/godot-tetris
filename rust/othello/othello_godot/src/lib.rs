use godot::prelude::*;
use othello_game::game::{Board, Player, Cell, GameState};
use othello_game::ai::Ai;

struct OthelloGodot;

#[gdextension]
unsafe impl ExtensionLibrary for OthelloGodot {}

#[derive(GodotClass)]
#[class(base=Node)]
struct OthelloCore {
    base: Base<Node>,
    board: Board,
}

#[godot_api]
impl INode for OthelloCore {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            board: Board::new(),
        }
    }

    fn ready(&mut self) {
        godot_print!("OthelloCore ready");
    }
}

#[godot_api]
impl OthelloCore {
    #[func]
    fn reset(&mut self) {
        self.board = Board::new();
    }

    #[func]
    fn make_move(&mut self, r: i32, c: i32) -> bool {
        if r < 0 || r >= 8 || c < 0 || c >= 8 {
            return false;
        }
        self.board.make_move(r as usize, c as usize)
    }

    #[func]
    fn ai_move(&mut self) -> bool {
        if let Some((r, c)) = Ai::get_best_move(&self.board, self.board.current_player) {
            self.board.make_move(r, c)
        } else {
            false
        }
    }

    #[func]
    fn get_valid_moves(&self) -> Array<Vector2i> {
        let mut arr = Array::new();
        let moves = self.board.get_valid_moves(self.board.current_player);
        for (r, c) in moves {
            arr.push(Vector2i::new(c as i32, r as i32));
        }
        arr
    }

    #[func]
    fn snapshot(&self) -> Dictionary {
        let mut result = Dictionary::new();
        
        let mut grid = PackedInt32Array::new();
        for r in 0..8 {
            for c in 0..8 {
                let val = match self.board.grid[r][c] {
                    Cell::Empty => 0,
                    Cell::Piece(Player::Black) => 1,
                    Cell::Piece(Player::White) => 2,
                };
                grid.push(val);
            }
        }
        result.set("grid", grid);

        let current_player_val = match self.board.current_player {
            Player::Black => 1,
            Player::White => 2,
        };
        result.set("current_player", current_player_val);

        let (black_count, white_count) = self.board.count_pieces();
        result.set("black_count", black_count as i64);
        result.set("white_count", white_count as i64);

        let mut game_over = false;
        let mut winner = 0;
        match self.board.state {
            GameState::Playing => {}
            GameState::GameOver { winner: w } => {
                game_over = true;
                winner = match w {
                    Some(Player::Black) => 1,
                    Some(Player::White) => 2,
                    None => 0,
                };
            }
        }
        result.set("game_over", game_over);
        result.set("winner", winner);

        result
    }
}
