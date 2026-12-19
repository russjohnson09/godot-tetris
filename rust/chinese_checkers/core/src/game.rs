//! Chinese checkers rules on the 121-hole star board: steps and
//! (chain) jumps over neighbouring pieces, 2/3/4/6-player setups,
//! the race to fill the opposite point, and undo. There are no
//! captures; pieces are never removed.
//!
//! Front-ends drive one step at a time with
//! [`ChineseCheckersGame::make_step`], mirroring `rust/checkers`:
//! after a jump the same piece may jump again (and may stop after
//! any jump via [`ChineseCheckersGame::end_turn`]); a quiet step
//! or a jump with no continuation ends the turn automatically.
//! Complete turns are enumerated by
//! [`ChineseCheckersGame::legal_turns`] for AIs/front-ends that
//! prefer whole-turn moves.
//!
//! Turn rules implemented:
//! - A piece steps to an adjacent empty hole, or jumps over an
//!   adjacent piece (either colour) into the empty hole directly
//!   beyond it. Jumps may chain within one turn (direction may
//!   change), but a piece may not be jumped over twice in one
//!   turn and may not revisit a hole it has occupied this turn.
//! - The player may stop a jump chain after any jump.
//! - A player wins by occupying all 10 holes of the point
//!   opposite their home point. (Pieces are never captured, so
//!   this is exactly "all of a player's pieces are home".)
//! - Threefold repetition of a completed-turn position is a draw
//!   (a house rule stated here because casual games need some
//!   termination rule; official play is usually by agreement).
//!
//! Background: <https://en.wikipedia.org/wiki/Chinese_checkers>

use std::collections::HashMap;

use crate::board::{Corner, Cube, all_holes};

/// One step or jump within a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub from: Cube,
    pub to: Cube,
    /// The jumped-over hole, for jumps.
    pub jumped: Option<Cube>,
}

/// A complete turn: the start hole followed by every landing hole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub path: Vec<Cube>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepOutcome {
    pub from: Cube,
    pub to: Cube,
    pub jumped: Option<Cube>,
    /// True when the turn ended (quiet step, a jump with no
    /// continuation, or a win/draw).
    pub turn_ended: bool,
    /// True when the same piece may jump again this turn.
    pub can_jump_again: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Playing,
    Won(usize),
    Draw,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveError {
    GameOver,
    NoPieceAtFrom,
    WrongPlayer,
    IllegalStep,
    NotMidJump,
    PassNotAllowed,
    InvalidTurn,
}

impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MoveError::GameOver => write!(f, "the game is over"),
            MoveError::NoPieceAtFrom => write!(f, "there is no piece on that hole"),
            MoveError::WrongPlayer => write!(f, "that piece belongs to another player"),
            MoveError::IllegalStep => write!(f, "that step or jump is not legal"),
            MoveError::NotMidJump => write!(f, "no jump chain is in progress to end"),
            MoveError::PassNotAllowed => {
                write!(f, "a move is available, so passing is not allowed")
            }
            MoveError::InvalidTurn => write!(f, "that turn path is not legal in this position"),
        }
    }
}
impl std::error::Error for MoveError {}

#[derive(Clone)]
struct MidJump {
    pos: Cube,
    jumped: Vec<Cube>,
    visited: Vec<Cube>,
}

#[derive(Clone)]
struct Snapshot {
    board: HashMap<Cube, usize>,
    current: usize,
    mid: Option<MidJump>,
    status: GameStatus,
    position_counts: HashMap<String, u32>,
}

/// Corners used for each supported player count, in turn order.
/// Every player's target is the corner opposite their home.
pub fn corners_for_count(count: usize) -> Option<Vec<Corner>> {
    match count {
        2 => Some(vec![Corner::ZMinus, Corner::ZPlus]),
        3 => Some(vec![Corner::ZMinus, Corner::YMinus, Corner::XMinus]),
        4 => Some(vec![
            Corner::ZMinus,
            Corner::XPlus,
            Corner::ZPlus,
            Corner::XMinus,
        ]),
        6 => Some(Corner::ALL.to_vec()),
        _ => None,
    }
}

/// Full game state.
#[derive(Clone)]
pub struct ChineseCheckersGame {
    board: HashMap<Cube, usize>,
    corners: Vec<Corner>,
    pub current_player: usize,
    mid: Option<MidJump>,
    status: GameStatus,
    position_counts: HashMap<String, u32>,
    history: Vec<Snapshot>,
}

impl ChineseCheckersGame {
    /// Standard two-player game (bottom point vs top point; player 0
    /// starts at the bottom).
    pub fn new() -> ChineseCheckersGame {
        Self::from_corners(vec![Corner::ZMinus, Corner::ZPlus])
    }

    pub fn new_with_player_count(count: usize) -> Option<ChineseCheckersGame> {
        Some(Self::from_corners(corners_for_count(count)?))
    }

    fn from_corners(corners: Vec<Corner>) -> ChineseCheckersGame {
        let mut board = HashMap::new();
        for (player, corner) in corners.iter().enumerate() {
            for cell in corner.cells() {
                board.insert(cell, player);
            }
        }
        let mut game = ChineseCheckersGame {
            board,
            corners,
            current_player: 0,
            mid: None,
            status: GameStatus::Playing,
            position_counts: HashMap::new(),
            history: Vec::new(),
        };
        game.record_position();
        game
    }

    /// Build a position from `(hole, player)` pieces for the given
    /// home corners; turn order is the order of `corners`.
    pub fn from_position(
        pieces: &[(Cube, usize)],
        corners: &[Corner],
        current_player: usize,
    ) -> ChineseCheckersGame {
        let mut game = ChineseCheckersGame {
            board: pieces.iter().copied().collect(),
            corners: corners.to_vec(),
            current_player,
            mid: None,
            status: GameStatus::Playing,
            position_counts: HashMap::new(),
            history: Vec::new(),
        };
        game.record_position();
        game
    }

    pub fn player_count(&self) -> usize {
        self.corners.len()
    }
    pub fn player_home(&self, player: usize) -> Corner {
        self.corners[player]
    }
    pub fn player_target(&self, player: usize) -> Corner {
        self.corners[player].opposite()
    }
    pub fn piece_at(&self, hole: Cube) -> Option<usize> {
        self.board.get(&hole).copied()
    }
    pub fn pieces_of(&self, player: usize) -> Vec<Cube> {
        let mut pieces: Vec<Cube> = self
            .board
            .iter()
            .filter(|&(_, &p)| p == player)
            .map(|(&hole, _)| hole)
            .collect();
        pieces.sort();
        pieces
    }
    pub fn status(&self) -> GameStatus {
        self.status
    }
    pub fn is_game_over(&self) -> bool {
        self.status != GameStatus::Playing
    }
    pub fn winner(&self) -> Option<usize> {
        match self.status {
            GameStatus::Won(player) => Some(player),
            _ => None,
        }
    }
    /// The piece that must continue jumping, if a jump chain is open.
    pub fn mid_jump_piece(&self) -> Option<Cube> {
        self.mid.as_ref().map(|m| m.pos)
    }
    pub fn is_mid_jump(&self) -> bool {
        self.mid.is_some()
    }

    fn snapshot(&mut self) {
        self.history.push(Snapshot {
            board: self.board.clone(),
            current: self.current_player,
            mid: self.mid.clone(),
            status: self.status,
            position_counts: self.position_counts.clone(),
        });
    }

    /// Restore the state before the last step/turn action.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(s) => {
                self.board = s.board;
                self.current_player = s.current;
                self.mid = s.mid;
                self.status = s.status;
                self.position_counts = s.position_counts;
                true
            }
            None => false,
        }
    }

    fn position_key(&self) -> String {
        let mut pieces: Vec<(Cube, usize)> = self.board.iter().map(|(&c, &p)| (c, p)).collect();
        pieces.sort();
        let mut key = format!("{}|{:?}|", self.current_player, self.corners);
        for (cube, player) in pieces {
            key.push_str(&format!("{player}@{}:{}:{};", cube.x, cube.y, cube.z));
        }
        key
    }

    fn record_position(&mut self) {
        let key = self.position_key();
        *self.position_counts.entry(key).or_insert(0) += 1;
    }

    fn jump_steps_from(&self, pos: Cube, jumped: &[Cube], visited: &[Cube]) -> Vec<Step> {
        let mut steps = Vec::new();
        for dir in Cube::DIRECTIONS {
            let over = pos.neighbor(dir);
            let landing = over.neighbor(dir);
            if landing.is_valid()
                && self.board.contains_key(&over)
                && !self.board.contains_key(&landing)
                && !jumped.contains(&over)
                && !visited.contains(&landing)
            {
                steps.push(Step {
                    from: pos,
                    to: landing,
                    jumped: Some(over),
                });
            }
        }
        steps
    }

    /// Legal steps/jumps for the piece on `pos`. During an open
    /// jump chain this is only the jumping piece's jumps.
    pub fn legal_steps_from(&self, pos: Cube) -> Vec<Step> {
        if self.is_game_over() {
            return Vec::new();
        }
        match self.mid.clone() {
            Some(mid) => {
                if mid.pos != pos {
                    Vec::new()
                } else {
                    self.jump_steps_from(pos, &mid.jumped, &mid.visited)
                }
            }
            None => {
                if self.piece_at(pos) != Some(self.current_player) {
                    return Vec::new();
                }
                let mut steps = Vec::new();
                for dir in Cube::DIRECTIONS {
                    let to = pos.neighbor(dir);
                    if to.is_valid() && !self.board.contains_key(&to) {
                        steps.push(Step {
                            from: pos,
                            to,
                            jumped: None,
                        });
                    }
                }
                steps.extend(self.jump_steps_from(pos, &[], &[pos]));
                steps
            }
        }
    }

    pub fn has_legal_moves(&self) -> bool {
        match self.mid.clone() {
            Some(mid) => !self.legal_steps_from(mid.pos).is_empty(),
            None => self
                .pieces_of(self.current_player)
                .iter()
                .any(|&pos| !self.legal_steps_from(pos).is_empty()),
        }
    }

    fn player_has_won(&self, player: usize) -> bool {
        let target = self.player_target(player);
        target
            .cells()
            .iter()
            .all(|&cell| self.piece_at(cell) == Some(player))
    }

    fn finish_turn(&mut self) {
        let mover = self.current_player;
        self.mid = None;
        if self.player_has_won(mover) {
            self.status = GameStatus::Won(mover);
            return;
        }
        self.current_player = (mover + 1) % self.corners.len();
        self.record_position();
        let key = self.position_key();
        if self.position_counts.get(&key).copied().unwrap_or(0) >= 3 {
            self.status = GameStatus::Draw;
        }
    }
    /// Play one step or jump. A jump with a continuation leaves
    /// the turn open (the same piece must be moved next, if at
    /// all); call [`end_turn`](Self::end_turn) to stop the chain.
    pub fn make_step(&mut self, from: Cube, to: Cube) -> Result<StepOutcome, MoveError> {
        if self.is_game_over() {
            return Err(MoveError::GameOver);
        }
        let owner = self.piece_at(from).ok_or(MoveError::NoPieceAtFrom)?;
        if owner != self.current_player || self.mid.as_ref().is_some_and(|m| m.pos != from) {
            return Err(MoveError::WrongPlayer);
        }
        let step = self
            .legal_steps_from(from)
            .into_iter()
            .find(|s| s.to == to)
            .ok_or(MoveError::IllegalStep)?;
        self.snapshot();
        self.board.remove(&from);
        self.board.insert(to, owner);
        match step.jumped {
            None => {
                self.finish_turn();
                Ok(StepOutcome {
                    from,
                    to,
                    jumped: None,
                    turn_ended: self.mid.is_none(),
                    can_jump_again: false,
                })
            }
            Some(over) => {
                let (jumped, visited) = match self.mid.take() {
                    Some(mut mid) => {
                        mid.jumped.push(over);
                        mid.visited.push(to);
                        (mid.jumped, mid.visited)
                    }
                    None => (vec![over], vec![from, to]),
                };
                let continuations = self.jump_steps_from(to, &jumped, &visited);
                if continuations.is_empty() || self.player_has_won(owner) {
                    self.mid = None;
                    self.finish_turn();
                    Ok(StepOutcome {
                        from,
                        to,
                        jumped: step.jumped,
                        turn_ended: true,
                        can_jump_again: false,
                    })
                } else {
                    self.mid = Some(MidJump {
                        pos: to,
                        jumped,
                        visited,
                    });
                    Ok(StepOutcome {
                        from,
                        to,
                        jumped: step.jumped,
                        turn_ended: false,
                        can_jump_again: true,
                    })
                }
            }
        }
    }

    /// Voluntarily stop an open jump chain, ending the turn.
    pub fn end_turn(&mut self) -> Result<(), MoveError> {
        if self.is_game_over() {
            return Err(MoveError::GameOver);
        }
        if self.mid.is_none() {
            return Err(MoveError::NotMidJump);
        }
        self.finish_turn();
        Ok(())
    }

    /// Pass, allowed only when the side to move has no legal step
    /// at all (a piece completely hemmed in). Rare, but it keeps
    /// multi-player games from deadlocking.
    pub fn pass_turn(&mut self) -> Result<(), MoveError> {
        if self.is_game_over() {
            return Err(MoveError::GameOver);
        }
        if self.mid.is_some() || self.has_legal_moves() {
            return Err(MoveError::PassNotAllowed);
        }
        self.snapshot();
        self.finish_turn();
        Ok(())
    }

    /// Every complete legal turn for the side to move: each quiet
    /// step, and each jump chain (every prefix is a legal turn,
    /// since a chain may stop after any jump). During an open jump
    /// chain, turns are continuations of that chain.
    pub fn legal_turns(&self) -> Vec<Turn> {
        if self.is_game_over() {
            return Vec::new();
        }
        let mut turns = Vec::new();
        match self.mid.clone() {
            Some(mid) => {
                self.extend_jumps(
                    mid.pos,
                    &mid.jumped,
                    &mid.visited,
                    vec![mid.pos],
                    &mut turns,
                );
            }
            None => {
                for pos in self.pieces_of(self.current_player) {
                    for step in self.legal_steps_from(pos) {
                        if step.jumped.is_none() {
                            turns.push(Turn {
                                path: vec![pos, step.to],
                            });
                        }
                    }
                    self.extend_jumps(pos, &[], &[pos], vec![pos], &mut turns);
                }
            }
        }
        turns
    }

    fn extend_jumps(
        &self,
        pos: Cube,
        jumped: &[Cube],
        visited: &[Cube],
        path: Vec<Cube>,
        turns: &mut Vec<Turn>,
    ) {
        for step in self.jump_steps_from(pos, jumped, visited) {
            let Some(over) = step.jumped else {
                continue;
            };
            let mut next_path = path.clone();
            next_path.push(step.to);
            turns.push(Turn {
                path: next_path.clone(),
            });
            let mut next_jumped = jumped.to_vec();
            next_jumped.push(over);
            let mut next_visited = visited.to_vec();
            next_visited.push(step.to);
            self.extend_jumps(step.to, &next_jumped, &next_visited, next_path, turns);
        }
    }

    /// Play a complete turn. The whole path is validated on a clone
    /// first, so an illegal path changes nothing.
    pub fn make_turn(&mut self, turn: &Turn) -> Result<(), MoveError> {
        if self.is_game_over() {
            return Err(MoveError::GameOver);
        }
        if turn.path.len() < 2 {
            return Err(MoveError::InvalidTurn);
        }
        let mut sim = self.clone();
        for window in turn.path.windows(2) {
            sim.make_step(window[0], window[1])
                .map_err(|_| MoveError::InvalidTurn)?;
        }
        if sim.mid.is_some() {
            sim.end_turn().map_err(|_| MoveError::InvalidTurn)?;
        }
        // Replay on the real game (each step snapshots, as with
        // make_step), then close the turn if a chain is still open.
        let start_len = self.history.len();
        let _ = start_len;
        for window in turn.path.windows(2) {
            self.make_step(window[0], window[1])
                .map_err(|_| MoveError::InvalidTurn)?;
        }
        if self.mid.is_some() {
            self.end_turn()?;
        }
        Ok(())
    }
}

impl Default for ChineseCheckersGame {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience: every valid hole (re-exported for front-ends).
pub fn holes() -> Vec<Cube> {
    all_holes()
}
