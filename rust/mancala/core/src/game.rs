//! Kalah/Mancala game state, rules, and legal-move handling.
//!
//! Pit layout (indices increase counterclockwise, the sowing
//! direction):
//!
//! ```text
//!             North (top row, left to right: 12..7)
//!   [13]                    7  8  9 10 11 12   (store)
//!    N store                          S store [6]
//!            South (bottom row, left to right: 0..5)
//! ```
//!
//! - South owns pits `0..6` and store `6`.
//! - North owns pits `7..13` and store `13`.
//! - The pit opposite pit `i` (non-store) is `12 - i`.
//!
//! Every successful move first pushes a full snapshot onto the undo
//! history, so [`MancalaGame::undo`] restores the exact prior state.

use std::fmt;
use std::ops::Range;

/// Number of pits (excluding the store) on each side of the board.
pub const PITS_PER_SIDE: usize = 6;
/// Total pits on the board: both sides' pits plus both stores.
pub const PIT_COUNT: usize = 2 * (PITS_PER_SIDE + 1);
/// Seeds in each pit at the start of a standard Kalah(6,4) game.
pub const SEEDS_PER_PIT: u8 = 4;
/// Total seeds in play; conserved by every move.
pub const TOTAL_SEEDS: u8 = 48;
/// Index of South's store.
pub const SOUTH_STORE: usize = 6;
/// Index of North's store.
pub const NORTH_STORE: usize = 13;

/// One of the two players. South sits at the bottom of the usual board
/// diagram and moves first; North sits at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    South,
    North,
}

impl Player {
    /// The other player.
    pub fn opponent(self) -> Self {
        match self {
            Player::South => Player::North,
            Player::North => Player::South,
        }
    }

    /// Short display name ("South" / "North").
    pub fn name(self) -> &'static str {
        match self {
            Player::South => "South",
            Player::North => "North",
        }
    }

    /// Range of this player's six playable pits.
    pub fn pit_range(self) -> Range<usize> {
        match self {
            Player::South => 0..PITS_PER_SIDE,
            Player::North => SOUTH_STORE + 1..PIT_COUNT - 1,
        }
    }

    /// Index of this player's store.
    pub fn store(self) -> usize {
        match self {
            Player::South => SOUTH_STORE,
            Player::North => NORTH_STORE,
        }
    }

    /// Whether `pit` is one of this player's six playable pits.
    pub fn owns(self, pit: usize) -> bool {
        self.pit_range().contains(&pit)
    }

    /// Whether `pit` is any player's store.
    pub fn is_store(pit: usize) -> bool {
        pit == SOUTH_STORE || pit == NORTH_STORE
    }
}

/// Lifecycle of the game: still being played, or finished with an
/// optional winner (`None` on a draw).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    GameOver { winner: Option<Player> },
}

/// Why [`MancalaGame::make_move`] rejected a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    /// The game is already over.
    GameOver,
    /// Pit index out of range, or a store (stores are never playable).
    InvalidPit,
    /// The pit belongs to the opponent (or it is not their turn).
    WrongSide,
    /// The pit holds no seeds to sow.
    EmptyPit,
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            MoveError::GameOver => "the game is over",
            MoveError::InvalidPit => "not a playable pit",
            MoveError::WrongSide => "that pit belongs to the other player",
            MoveError::EmptyPit => "that pit is empty",
        };
        write!(f, "{message}")
    }
}

/// What a successful move did, for front-ends that want feedback
/// (status messages, highlights). `captured` counts every seed that
/// moved into the mover's store by capturing this move (0 when no
/// capture happened); it does not count seeds merely sown into the
/// store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveOutcome {
    /// Pit the last sown seed landed in.
    pub last_pit: usize,
    /// Seeds captured into the mover's store by the capture rule.
    pub captured: u8,
    /// Whether the mover keeps the turn (last seed in own store).
    pub extra_turn: bool,
}

/// Full clone of the mutable game state, used for undo.
#[derive(Clone, Debug)]
struct Snapshot {
    pits: [u8; PIT_COUNT],
    current_player: Player,
    state: GameState,
    moves_made: usize,
}

#[derive(Clone, Debug)]
pub struct MancalaGame {
    /// Seed count of every pit/store, indexed as in the module docs.
    pub pits: [u8; PIT_COUNT],
    /// Whose turn it is (unchanged after a free turn).
    pub current_player: Player,
    /// Playing, or finished with the winner decided.
    pub state: GameState,
    /// Successful moves taken so far.
    pub moves_made: usize,
    history: Vec<Snapshot>,
}

/// The pit across the board from `pit` (both must be non-store pits).
fn opposite_pit(pit: usize) -> usize {
    SOUTH_STORE + PITS_PER_SIDE - pit
}

/// Next pit counterclockwise from `pit` when `mover` is sowing: the
/// following index, wrapping at the end of the board and skipping the
/// opponent's store.
fn next_pit(mover: Player, pit: usize) -> usize {
    let mut next = (pit + 1) % PIT_COUNT;
    if next == mover.opponent().store() {
        next = (next + 1) % PIT_COUNT;
    }
    next
}

impl MancalaGame {
    /// Standard Kalah(6,4) starting position: four seeds in every pit,
    /// empty stores, South to move.
    pub fn new() -> Self {
        let mut pits = [0; PIT_COUNT];
        for pit in Player::South.pit_range().chain(Player::North.pit_range()) {
            pits[pit] = SEEDS_PER_PIT;
        }
        MancalaGame {
            pits,
            current_player: Player::South,
            state: GameState::Playing,
            moves_made: 0,
            history: Vec::new(),
        }
    }

    /// A game from an explicit position (used by tests and front-ends
    /// that build custom setups). If either side is already empty the
    /// position is settled as a finished game (remaining seeds swept,
    /// winner decided) so the state is always consistent.
    pub fn from_pits(pits: [u8; PIT_COUNT], current_player: Player) -> Self {
        let mut game = MancalaGame {
            pits,
            current_player,
            state: GameState::Playing,
            moves_made: 0,
            history: Vec::new(),
        };
        game.finish_if_side_empty();
        game
    }

    /// Seeds currently in `player`'s store.
    pub fn store_seeds(&self, player: Player) -> u8 {
        self.pits[player.store()]
    }

    /// `(south_store, north_store)` seed counts.
    pub fn scores(&self) -> (u8, u8) {
        (
            self.store_seeds(Player::South),
            self.store_seeds(Player::North),
        )
    }

    /// Total seeds sitting in `player`'s six pits (store excluded).
    pub fn side_total(&self, player: Player) -> u32 {
        player
            .pit_range()
            .map(|pit| u32::from(self.pits[pit]))
            .sum()
    }

    /// Total seeds on the whole board (always [`TOTAL_SEEDS`] in a
    /// standard game; custom positions keep whatever they started
    /// with).
    pub fn total_seeds(&self) -> u32 {
        self.pits.iter().map(|&seeds| u32::from(seeds)).sum()
    }

    /// True once the game has finished.
    pub fn is_game_over(&self) -> bool {
        self.state != GameState::Playing
    }

    /// Winner once the game is over (`None` while playing, and `None`
    /// on a draw).
    pub fn winner(&self) -> Option<Player> {
        match self.state {
            GameState::GameOver { winner } => winner,
            GameState::Playing => None,
        }
    }

    /// Pits `player` may legally sow from: their own non-empty pits,
    /// in board order. Empty once the game is over.
    pub fn legal_moves(&self, player: Player) -> Vec<usize> {
        if self.is_game_over() {
            return Vec::new();
        }
        player
            .pit_range()
            .filter(|&pit| self.pits[pit] > 0)
            .collect()
    }

    /// Whether `pit` is currently a legal move for the player to move.
    pub fn is_legal_move(&self, pit: usize) -> bool {
        pit < PIT_COUNT
            && !Player::is_store(pit)
            && self.current_player.owns(pit)
            && self.pits[pit] > 0
            && !self.is_game_over()
    }

    /// Sow pit `pit` for the current player and resolve the turn.
    ///
    /// On success returns what the move did ([`MoveOutcome`]); on
    /// failure the game is left untouched and the reason is returned
    /// as a [`MoveError`].
    pub fn make_move(&mut self, pit: usize) -> Result<MoveOutcome, MoveError> {
        self.check_move(pit)?;
        self.push_snapshot();
        self.moves_made += 1;

        let mover = self.current_player;
        let last_pit = self.sow(pit, mover);
        let extra_turn = last_pit == mover.store();
        let captured = self.apply_capture(mover, last_pit);

        if !extra_turn {
            self.current_player = mover.opponent();
        }
        self.finish_if_side_empty();

        Ok(MoveOutcome {
            last_pit,
            captured,
            extra_turn,
        })
    }

    /// Validate a move without changing anything.
    fn check_move(&self, pit: usize) -> Result<(), MoveError> {
        if self.is_game_over() {
            return Err(MoveError::GameOver);
        }
        if pit >= PIT_COUNT || Player::is_store(pit) {
            return Err(MoveError::InvalidPit);
        }
        if !self.current_player.owns(pit) {
            return Err(MoveError::WrongSide);
        }
        if self.pits[pit] == 0 {
            return Err(MoveError::EmptyPit);
        }
        Ok(())
    }

    /// Pick up `start`'s seeds and drop them one per pit
    /// counterclockwise (skipping the opponent's store). Returns the
    /// pit the last seed landed in.
    fn sow(&mut self, start: usize, mover: Player) -> usize {
        let mut seeds_left = self.pits[start];
        self.pits[start] = 0;
        let mut pit = start;
        while seeds_left > 0 {
            pit = next_pit(mover, pit);
            self.pits[pit] += 1;
            seeds_left -= 1;
        }
        pit
    }

    /// Capture rule: a last seed landing in a pit that now holds
    /// exactly one seed on the mover's own side captures that seed
    /// plus the whole opposite pit into the mover's store. Returns
    /// how many seeds were captured (0 when the rule does not fire).
    fn apply_capture(&mut self, mover: Player, last_pit: usize) -> u8 {
        if !mover.owns(last_pit) || self.pits[last_pit] != 1 {
            return 0;
        }
        let opposite = opposite_pit(last_pit);
        let captured = self.pits[last_pit] + self.pits[opposite];
        let store = mover.store();
        self.pits[store] = self.pits[store].saturating_add(captured);
        self.pits[last_pit] = 0;
        self.pits[opposite] = 0;
        captured
    }

    /// Endgame: when either side's pits are all empty, sweep every
    /// seed left on the other side into that player's store and
    /// decide the winner (equal stores is a draw).
    fn finish_if_side_empty(&mut self) {
        if self.is_game_over() {
            return;
        }
        if self.side_total(Player::South) > 0 && self.side_total(Player::North) > 0 {
            return;
        }
        for player in [Player::South, Player::North] {
            let remaining = self.side_total(player);
            if remaining > 0 {
                let gained = u8::try_from(remaining).unwrap_or(u8::MAX);
                let store = player.store();
                self.pits[store] = self.pits[store].saturating_add(gained);
                for pit in player.pit_range() {
                    self.pits[pit] = 0;
                }
            }
        }
        self.state = GameState::GameOver {
            winner: self.decide_winner(),
        };
    }

    /// Higher store wins; equal stores draw.
    fn decide_winner(&self) -> Option<Player> {
        let (south, north) = self.scores();
        match south.cmp(&north) {
            std::cmp::Ordering::Greater => Some(Player::South),
            std::cmp::Ordering::Less => Some(Player::North),
            std::cmp::Ordering::Equal => None,
        }
    }

    fn push_snapshot(&mut self) {
        self.history.push(Snapshot {
            pits: self.pits,
            current_player: self.current_player,
            state: self.state,
            moves_made: self.moves_made,
        });
    }

    /// Undo the last move, restoring the exact prior position
    /// (including turn and move count). Returns `false` when there is
    /// nothing to undo.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(snapshot) => {
                self.pits = snapshot.pits;
                self.current_player = snapshot.current_player;
                self.state = snapshot.state;
                self.moves_made = snapshot.moves_made;
                true
            }
            None => false,
        }
    }
}

impl Default for MancalaGame {
    fn default() -> Self {
        MancalaGame::new()
    }
}
