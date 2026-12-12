//! Scrabble game state and rules: tile bag, racks, word placement
//! validation and scoring, exchanges, passes and end-of-game
//! adjustments, for two players. Rendering/input live elsewhere;
//! front-ends drive the game through [`ScrabbleGame::play`],
//! [`ScrabbleGame::exchange`] and [`ScrabbleGame::pass_turn`].
//!
//! A turn is described by a [`Play`]: a starting cell, a direction
//! and a word string covering every cell from the start to the end
//! of the word (including cells already on the board). In the word
//! string an upper-case letter consumes that letter tile from the
//! rack, a lower-case letter consumes a blank tile and stands for
//! that letter on the board (worth 0 points), and cells already
//! occupied on the board must match their letter (either case).

use crate::board::{
    BINGO_BONUS, BOARD_SIZE, CENTER, MAX_SCORLESS_TURNS, Premium, RACK_SIZE, Rng, letter_value,
    premium_at, tile_distribution,
};
use crate::dictionary::is_word;

/// A tile in the bag or on a rack. Blanks have `letter == ' '`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RackTile {
    pub letter: char,
}

impl RackTile {
    pub fn new(letter: char) -> RackTile {
        RackTile {
            letter: if letter == '?' {
                ' '
            } else {
                letter.to_ascii_uppercase()
            },
        }
    }
    pub fn is_blank(&self) -> bool {
        self.letter == ' '
    }
    pub fn value(&self) -> u32 {
        letter_value(self.letter)
    }
    /// Display character (`'?'` for blanks).
    pub fn display(&self) -> char {
        if self.is_blank() { '?' } else { self.letter }
    }
}

/// A tile already on the board: the letter it shows and whether it
/// came from a blank (such tiles score 0 forever).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedTile {
    pub letter: char,
    pub blank: bool,
}

impl PlacedTile {
    pub fn value(&self) -> u32 {
        if self.blank {
            0
        } else {
            letter_value(self.letter)
        }
    }
}

/// One word-placement turn; see the module docs for word encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Play {
    pub x: usize,
    pub y: usize,
    pub horizontal: bool,
    pub word: String,
}

impl Play {
    pub fn horizontal(x: usize, y: usize, word: &str) -> Play {
        Play {
            x,
            y,
            horizontal: true,
            word: word.to_string(),
        }
    }
    pub fn vertical(x: usize, y: usize, word: &str) -> Play {
        Play {
            x,
            y,
            horizontal: false,
            word: word.to_string(),
        }
    }
    pub fn end(&self) -> (usize, usize) {
        let n = self.word.len().saturating_sub(1);
        if self.horizontal {
            (self.x + n, self.y)
        } else {
            (self.x, self.y + n)
        }
    }
}

/// Why a turn was rejected. A rejected turn leaves the game untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveError {
    GameOver,
    EmptyWord,
    OutOfBounds,
    NoNewTiles,
    DoesNotCoverCenter,
    NotConnected,
    LetterMismatch { x: usize, y: usize },
    TileNotOnRack(char),
    InvalidWord(String),
    ExchangeTooFewInBag,
    TileNotInExchange(char),
}

impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MoveError::GameOver => write!(f, "the game is over"),
            MoveError::EmptyWord => write!(f, "the word is empty"),
            MoveError::OutOfBounds => write!(f, "the word runs off the board"),
            MoveError::NoNewTiles => write!(f, "the play places no new tiles"),
            MoveError::DoesNotCoverCenter => {
                write!(f, "the first play must cover the center square")
            }
            MoveError::NotConnected => {
                write!(f, "the play must touch a tile already on the board")
            }
            MoveError::LetterMismatch { x, y } => {
                write!(f, "letter at ({x}, {y}) does not match the board")
            }
            MoveError::TileNotOnRack(c) => write!(f, "tile '{c}' is not on your rack"),
            MoveError::InvalidWord(w) => write!(f, "'{w}' is not in the word list"),
            MoveError::ExchangeTooFewInBag => {
                write!(
                    f,
                    "tiles can only be exchanged when at least 7 remain in the bag"
                )
            }
            MoveError::TileNotInExchange(c) => write!(f, "tile '{c}' is not on your rack"),
        }
    }
}
impl std::error::Error for MoveError {}

#[derive(Clone)]
struct Snapshot {
    board: Box<[[Option<PlacedTile>; BOARD_SIZE]; BOARD_SIZE]>,
    racks: [Vec<RackTile>; 2],
    bag: Vec<RackTile>,
    scores: [i32; 2],
    current: usize,
    scoreless: u32,
    over: bool,
}

/// Full state of a two-player Scrabble game.
#[derive(Clone)]
pub struct ScrabbleGame {
    board: Box<[[Option<PlacedTile>; BOARD_SIZE]; BOARD_SIZE]>,
    racks: [Vec<RackTile>; 2],
    bag: Vec<RackTile>,
    scores: [i32; 2],
    /// 0 or 1: player to move.
    pub current_player: usize,
    scoreless_turns: u32,
    over: bool,
    history: Vec<Snapshot>,
}

impl ScrabbleGame {
    /// New game with a freshly shuffled bag and 7 tiles per rack.
    pub fn new() -> ScrabbleGame {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5EED);
        Self::new_with_seed(seed)
    }

    pub fn new_with_seed(seed: u64) -> ScrabbleGame {
        let mut bag: Vec<RackTile> = tile_distribution()
            .iter()
            .flat_map(|(letter, count)| (0..*count).map(move |_| RackTile::new(*letter)))
            .collect();
        Rng::new(seed).shuffle(&mut bag);
        let mut game = ScrabbleGame {
            board: Box::new([[None; BOARD_SIZE]; BOARD_SIZE]),
            racks: [Vec::new(), Vec::new()],
            bag,
            scores: [0, 0],
            current_player: 0,
            scoreless_turns: 0,
            over: false,
            history: Vec::new(),
        };
        game.refill(0);
        game.refill(1);
        game
    }

    /// Build a game from an arbitrary position (tests, puzzles,
    /// saved games). `board` entries are `(x, y, letter, from_blank)`;
    /// rack/bag letters use `' '`/`'?'` for blanks. No validation of
    /// tile totals is performed.
    pub fn from_position(
        board: &[(usize, usize, char, bool)],
        racks: [&[char]; 2],
        bag: &[char],
        scores: [i32; 2],
        current_player: usize,
    ) -> ScrabbleGame {
        let mut cells = Box::new([[None; BOARD_SIZE]; BOARD_SIZE]);
        for &(x, y, letter, blank) in board {
            cells[y][x] = Some(PlacedTile {
                letter: letter.to_ascii_uppercase(),
                blank,
            });
        }
        ScrabbleGame {
            board: cells,
            racks: [
                racks[0].iter().map(|&c| RackTile::new(c)).collect(),
                racks[1].iter().map(|&c| RackTile::new(c)).collect(),
            ],
            bag: bag.iter().map(|&c| RackTile::new(c)).collect(),
            scores,
            current_player,
            scoreless_turns: 0,
            over: false,
            history: Vec::new(),
        }
    }

    pub fn tile_at(&self, x: usize, y: usize) -> Option<PlacedTile> {
        self.board[y][x]
    }
    pub fn rack(&self, player: usize) -> &[RackTile] {
        &self.racks[player]
    }
    pub fn scores(&self) -> [i32; 2] {
        self.scores
    }
    pub fn tiles_in_bag(&self) -> usize {
        self.bag.len()
    }
    pub fn is_board_empty(&self) -> bool {
        self.board.iter().all(|row| row.iter().all(Option::is_none))
    }
    pub fn is_game_over(&self) -> bool {
        self.over
    }
    /// Winning player (0/1), or `None` while playing / on a tie.
    pub fn winner(&self) -> Option<usize> {
        if !self.over || self.scores[0] == self.scores[1] {
            return None;
        }
        Some(if self.scores[0] > self.scores[1] {
            0
        } else {
            1
        })
    }
    pub fn scoreless_turns(&self) -> u32 {
        self.scoreless_turns
    }

    fn snapshot(&mut self) {
        self.history.push(Snapshot {
            board: self.board.clone(),
            racks: self.racks.clone(),
            bag: self.bag.clone(),
            scores: self.scores,
            current: self.current_player,
            scoreless: self.scoreless_turns,
            over: self.over,
        });
    }

    /// Restore the state before the last successful turn.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(s) => {
                self.board = s.board;
                self.racks = s.racks;
                self.bag = s.bag;
                self.scores = s.scores;
                self.current_player = s.current;
                self.scoreless_turns = s.scoreless;
                self.over = s.over;
                true
            }
            None => false,
        }
    }

    fn refill(&mut self, player: usize) {
        while self.racks[player].len() < RACK_SIZE
            && let Some(tile) = self.bag.pop()
        {
            self.racks[player].push(tile);
        }
    }

    fn end_turn(&mut self, scorer: Option<usize>) {
        if scorer.is_none() {
            self.scoreless_turns += 1;
        } else {
            self.scoreless_turns = 0;
        }
        self.current_player = 1 - self.current_player;
        self.check_game_end();
    }

    fn check_game_end(&mut self) {
        if self.over {
            return;
        }
        let rack_sum = |game: &ScrabbleGame, p: usize| -> i32 {
            game.racks[p].iter().map(|t| t.value()).sum::<u32>() as i32
        };
        if self.bag.is_empty() && (self.racks[0].is_empty() || self.racks[1].is_empty()) {
            // Going out: the player still holding tiles loses their
            // face value, which the player who went out gains.
            let out = if self.racks[0].is_empty() { 0 } else { 1 };
            let held = rack_sum(self, 1 - out);
            self.scores[out] += held;
            self.scores[1 - out] -= held;
            self.over = true;
        } else if self.scoreless_turns >= MAX_SCORLESS_TURNS {
            for p in 0..2 {
                self.scores[p] -= rack_sum(self, p);
            }
            self.over = true;
        }
    }
    /// Score `play` would earn for the current player, validating it
    /// exactly as [`play`](Self::play) would, without changing state.
    pub fn score_play(&self, play: &Play) -> Result<u32, MoveError> {
        if self.over {
            return Err(MoveError::GameOver);
        }
        if play.word.is_empty() {
            return Err(MoveError::EmptyWord);
        }
        if !play.word.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(MoveError::InvalidWord(play.word.clone()));
        }
        let len = play.word.len();
        let (dx, dy): (i32, i32) = if play.horizontal { (1, 0) } else { (0, 1) };
        let new_cells: Vec<(usize, usize)> = (0..len)
            .map(|i| {
                Ok((
                    usize::try_from(play.x as i32 + dx * i as i32)
                        .map_err(|_| MoveError::OutOfBounds)?,
                    usize::try_from(play.y as i32 + dy * i as i32)
                        .map_err(|_| MoveError::OutOfBounds)?,
                ))
            })
            .collect::<Result<_, _>>()?;
        if new_cells
            .iter()
            .any(|&(x, y)| x >= BOARD_SIZE || y >= BOARD_SIZE)
        {
            return Err(MoveError::OutOfBounds);
        }
        // Tiles to place, rack consumption, and board fit.
        let mut placed: Vec<(usize, usize, PlacedTile)> = Vec::new();
        for (i, ch) in play.word.chars().enumerate() {
            let (x, y) = new_cells[i];
            match self.board[y][x] {
                Some(existing) => {
                    if existing.letter != ch.to_ascii_uppercase() {
                        return Err(MoveError::LetterMismatch { x, y });
                    }
                }
                None => placed.push((
                    x,
                    y,
                    PlacedTile {
                        letter: ch.to_ascii_uppercase(),
                        blank: ch.is_ascii_lowercase(),
                    },
                )),
            }
        }
        if placed.is_empty() {
            return Err(MoveError::NoNewTiles);
        }
        let mut rack: Vec<RackTile> = self.racks[self.current_player].clone();
        for &(_, _, tile) in &placed {
            let need = if tile.blank { ' ' } else { tile.letter };
            match rack.iter().position(|t| t.letter == need) {
                Some(pos) => {
                    rack.remove(pos);
                }
                None => {
                    return Err(MoveError::TileNotOnRack(if need == ' ' {
                        '?'
                    } else {
                        need
                    }));
                }
            }
        }
        // Connection: first play covers the centre; later plays must
        // overlap or touch an existing tile orthogonally.
        if self.is_board_empty() {
            if !placed.iter().any(|&(x, y, _)| x == CENTER && y == CENTER) {
                return Err(MoveError::DoesNotCoverCenter);
            }
        } else {
            let connected = placed.iter().any(|&(x, y, _)| {
                [(1, 0), (0, 1), (usize::MAX, 0), (0, usize::MAX)]
                    .iter()
                    .any(|&(ox, oy)| {
                        let nx = x.wrapping_add(ox);
                        let ny = y.wrapping_add(oy);
                        nx < BOARD_SIZE && ny < BOARD_SIZE && self.board[ny][nx].is_some()
                    })
                    || new_cells
                        .iter()
                        .any(|&(cx, cy)| self.board[cy][cx].is_some())
            });
            if !connected {
                return Err(MoveError::NotConnected);
            }
        }
        // Board with the play applied, for word extraction/scoring.
        let mut over = self.board.clone();
        for &(x, y, tile) in &placed {
            over[y][x] = Some(tile);
        }
        let is_new = |x: usize, y: usize| placed.iter().any(|&(px, py, _)| px == x && py == y);
        let segment = |x: usize, y: usize, dx: i32, dy: i32| -> Vec<(usize, usize, PlacedTile)> {
            let mut cells = Vec::new();
            let (mut cx, mut cy) = (x as i32 - dx, y as i32 - dy);
            while cx >= 0
                && cy >= 0
                && (cx as usize) < BOARD_SIZE
                && (cy as usize) < BOARD_SIZE
                && over[cy as usize][cx as usize].is_some()
            {
                cx -= dx;
                cy -= dy;
            }
            let (mut cx, mut cy) = (cx + dx, cy + dy);
            loop {
                if cx < 0 || cy < 0 || cx as usize >= BOARD_SIZE || cy as usize >= BOARD_SIZE {
                    break;
                }
                match over[cy as usize][cx as usize] {
                    Some(tile) => cells.push((cx as usize, cy as usize, tile)),
                    None => break,
                }
                cx += dx;
                cy += dy;
            }
            cells
        };
        let score_segment = |cells: &[(usize, usize, PlacedTile)]| -> (u32, String) {
            let (mut sum, mut word_mult) = (0u32, 1u32);
            let mut word = String::new();
            for &(x, y, tile) in cells {
                word.push(tile.letter);
                let mut value = tile.value();
                if is_new(x, y) {
                    match premium_at(x, y) {
                        Premium::DoubleLetter => value *= 2,
                        Premium::TripleLetter => value *= 3,
                        Premium::DoubleWord => word_mult *= 2,
                        Premium::TripleWord => word_mult *= 3,
                        Premium::None => {}
                    }
                }
                sum += value;
            }
            (sum * word_mult, word)
        };
        let (fx, fy) = new_cells[0];
        let main = segment(fx, fy, dx, dy);
        let mut total = 0u32;
        let mut any_word = false;
        if main.len() > 1 {
            let (score, word) = score_segment(&main);
            if !is_word(&word) {
                return Err(MoveError::InvalidWord(word));
            }
            total += score;
            any_word = true;
        }
        for &(x, y, _) in &placed {
            let cross = segment(x, y, dy, dx);
            if cross.len() > 1 {
                let (score, word) = score_segment(&cross);
                if !is_word(&word) {
                    return Err(MoveError::InvalidWord(word));
                }
                total += score;
                any_word = true;
            }
        }
        if !any_word {
            let (_, word) = score_segment(&main);
            return Err(MoveError::InvalidWord(word));
        }
        if placed.len() == RACK_SIZE {
            total += BINGO_BONUS;
        }
        Ok(total)
    }

    /// Play a word for the current player; returns the points scored.
    pub fn play(&mut self, play: &Play) -> Result<u32, MoveError> {
        let score = self.score_play(play)?;
        self.snapshot();
        let player = self.current_player;
        for (i, ch) in play.word.chars().enumerate() {
            let (x, y) = if play.horizontal {
                (play.x + i, play.y)
            } else {
                (play.x, play.y + i)
            };
            if self.board[y][x].is_none() {
                let tile = PlacedTile {
                    letter: ch.to_ascii_uppercase(),
                    blank: ch.is_ascii_lowercase(),
                };
                let need = if tile.blank { ' ' } else { tile.letter };
                if let Some(pos) = self.racks[player].iter().position(|t| t.letter == need) {
                    self.racks[player].remove(pos);
                }
                self.board[y][x] = Some(tile);
            }
        }
        self.scores[player] += score as i32;
        self.refill(player);
        self.end_turn(Some(player));
        Ok(score)
    }

    /// Exchange rack tiles (`'?'` = blank) with the bag. Requires at
    /// least 7 tiles in the bag, as in official play. Counts as a
    /// scoreless turn.
    pub fn exchange(&mut self, tiles: &[char]) -> Result<(), MoveError> {
        if self.over {
            return Err(MoveError::GameOver);
        }
        if tiles.is_empty() {
            return Err(MoveError::NoNewTiles);
        }
        if self.bag.len() < RACK_SIZE {
            return Err(MoveError::ExchangeTooFewInBag);
        }
        let mut rack: Vec<RackTile> = self.racks[self.current_player].clone();
        let mut taken = Vec::new();
        for &ch in tiles {
            let need = if ch == '?' {
                ' '
            } else {
                ch.to_ascii_uppercase()
            };
            match rack.iter().position(|t| t.letter == need) {
                Some(pos) => taken.push(rack.remove(pos)),
                None => return Err(MoveError::TileNotInExchange(ch)),
            }
        }
        self.snapshot();
        let player = self.current_player;
        self.racks[player] = rack;
        self.bag.extend(taken);
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5EED)
            ^ (self.scores[0] as u64) << 32
            ^ self.scores[1] as u64;
        Rng::new(seed).shuffle(&mut self.bag);
        self.refill(player);
        self.end_turn(None);
        Ok(())
    }

    /// Pass the turn (a scoreless turn).
    pub fn pass_turn(&mut self) -> Result<(), MoveError> {
        if self.over {
            return Err(MoveError::GameOver);
        }
        self.snapshot();
        self.end_turn(None);
        Ok(())
    }
}

impl Default for ScrabbleGame {
    fn default() -> Self {
        Self::new()
    }
}
