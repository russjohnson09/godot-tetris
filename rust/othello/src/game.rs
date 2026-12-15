#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    Black,
    White,
}

impl Player {
    pub fn opponent(self) -> Self {
        match self {
            Player::Black => Player::White,
            Player::White => Player::Black,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Piece(Player),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    GameOver { winner: Option<Player> },
}

pub struct Board {
    pub grid: [[Cell; 8]; 8],
    pub current_player: Player,
    pub state: GameState,
}

impl Board {
    pub fn new() -> Self {
        let mut grid = [[Cell::Empty; 8]; 8];
        // Standard initial position:
        // (3,3) = White, (4,3) = Black
        // (3,4) = Black, (4,4) = White
        grid[3][3] = Cell::Piece(Player::White);
        grid[4][3] = Cell::Piece(Player::Black);
        grid[3][4] = Cell::Piece(Player::Black);
        grid[4][4] = Cell::Piece(Player::White);

        Self {
            grid,
            current_player: Player::Black,
            state: GameState::Playing,
        }
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    pub fn get_valid_moves(&self, player: Player) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();
        if self.state != GameState::Playing {
            return moves;
        }

        for r in 0..8 {
            for c in 0..8 {
                if self.grid[r][c] == Cell::Empty
                    && !self.get_flipped_pieces(r, c, player).is_empty()
                {
                    moves.push((r, c));
                }
            }
        }
        moves
    }

    pub fn get_flipped_pieces(&self, r: usize, c: usize, player: Player) -> Vec<(usize, usize)> {
        let mut all_flipped = Vec::new();
        if self.grid[r][c] != Cell::Empty {
            return all_flipped;
        }

        let directions: [(isize, isize); 8] = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];

        let opponent = player.opponent();

        for &(dr, dc) in &directions {
            let mut current_flipped = Vec::new();
            let mut curr_r = r as isize + dr;
            let mut curr_c = c as isize + dc;
            let mut found_opponent = false;

            while (0..8).contains(&curr_r) && (0..8).contains(&curr_c) {
                let rr = curr_r as usize;
                let cc = curr_c as usize;
                match self.grid[rr][cc] {
                    Cell::Empty => {
                        break;
                    }
                    Cell::Piece(p) if p == opponent => {
                        found_opponent = true;
                        current_flipped.push((rr, cc));
                    }
                    Cell::Piece(p) if p == player => {
                        if found_opponent {
                            all_flipped.extend(current_flipped);
                        }
                        break;
                    }
                    _ => {}
                }
                curr_r += dr;
                curr_c += dc;
            }
        }

        all_flipped
    }

    pub fn make_move(&mut self, r: usize, c: usize) -> bool {
        if self.state != GameState::Playing {
            return false;
        }

        let flipped = self.get_flipped_pieces(r, c, self.current_player);
        if flipped.is_empty() {
            return false;
        }

        self.grid[r][c] = Cell::Piece(self.current_player);
        for (fr, fc) in flipped {
            self.grid[fr][fc] = Cell::Piece(self.current_player);
        }

        self.advance_turn();
        true
    }

    fn advance_turn(&mut self) {
        let next_player = self.current_player.opponent();
        if !self.get_valid_moves(next_player).is_empty() {
            self.current_player = next_player;
        } else if !self.get_valid_moves(self.current_player).is_empty() {
            // Next player has no moves, but current player does (so next player passes)
            // Keep current_player
        } else {
            // Neither player has moves -> Game Over
            self.state = GameState::GameOver {
                winner: self.calculate_winner(),
            };
        }
    }

    fn calculate_winner(&self) -> Option<Player> {
        let mut black_count = 0;
        let mut white_count = 0;

        for row in self.grid.iter() {
            for cell in row.iter() {
                match cell {
                    Cell::Piece(Player::Black) => black_count += 1,
                    Cell::Piece(Player::White) => white_count += 1,
                    Cell::Empty => {}
                }
            }
        }

        if black_count > white_count {
            Some(Player::Black)
        } else if white_count > black_count {
            Some(Player::White)
        } else {
            None // Draw
        }
    }

    pub fn count_pieces(&self) -> (usize, usize) {
        let mut black_count = 0;
        let mut white_count = 0;

        for row in self.grid.iter() {
            for cell in row.iter() {
                match cell {
                    Cell::Piece(Player::Black) => black_count += 1,
                    Cell::Piece(Player::White) => white_count += 1,
                    Cell::Empty => {}
                }
            }
        }
        (black_count, white_count)
    }
}
