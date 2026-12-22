//! English draughts (checkers) game state, rules, and legal-move
//! handling.
//!
//! Board coordinates are `(file, rank)` with `file`/`rank` in
//! `0..8`; rank 0 is the top row (Dark's crownhead) and rank 7 the
//! bottom row (Light's crownhead), as viewed from Light's side.
//!
//! ```text
//!        file  0 1 2 3 4 5 6 7
//! rank 0 (top)      . b . b . b . b    <- Dark crownhead
//! rank 1            b . b . b . b .
//! rank 2            . b . b . b . b
//! rank 3            . . . . . . . .
//! rank 4            . . . . . . . .
//! rank 5            . r . r . r . r    <- Light home rows
//! rank 6            r . r . r . r .
//! rank 7 (bottom)   . r . r . r . r    <- Light crownhead
//! ```
//!
//! Only dark squares, `(file + rank) % 2 == 1`, ever hold pieces.
//! Dark moves first (toward increasing rank); Light moves toward
//! decreasing rank.
//!
//! Every successful step first pushes a full snapshot onto the undo
//! history, so [`CheckersGame::undo`] restores the exact prior state
//! (including mid-multi-jump states).

use std::fmt;

/// Board width and height in squares.
pub const BOARD_SIZE: usize = 8;

/// A board square as `(file, rank)`, each in `0..BOARD_SIZE`.
pub type Square = (usize, usize);

/// One hop: destination square and, for a jump, the captured
/// piece's square (`None` for a quiet step).
pub type Hop = (Square, Option<Square>);

/// One player colour: Light (bottom, light) or Dark (top, dark).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Light,
    Dark,
}

impl Color {
    /// The other colour.
    pub fn opponent(self) -> Self {
        match self {
            Color::Light => Color::Dark,
            Color::Dark => Color::Light,
        }
    }

    /// Short display name ("Light" / "Dark").
    pub fn name(self) -> &'static str {
        match self {
            Color::Light => "Light",
            Color::Dark => "Dark",
        }
    }

    /// Rank direction a man of this colour advances (Light toward the
    /// top/opponent side, Dark toward the bottom).
    fn forward(self) -> i32 {
        match self {
            Color::Light => -1,
            Color::Dark => 1,
        }
    }

    /// Rank on which a man of this colour is crowned.
    fn crown_rank(self) -> usize {
        match self {
            Color::Light => 0,
            Color::Dark => BOARD_SIZE - 1,
        }
    }
}

/// A single piece: its colour and whether it has been crowned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Man(Color),
    King(Color),
}

impl Piece {
    /// Colour of this piece.
    pub fn color(self) -> Color {
        match self {
            Piece::Man(color) | Piece::King(color) => color,
        }
    }

    /// Whether this piece is a crowned king.
    pub fn is_king(self) -> bool {
        matches!(self, Piece::King(_))
    }

    /// The crowned version of this piece (kings stay kings).
    pub fn crowned(self) -> Piece {
        Piece::King(self.color())
    }
}

/// Lifecycle of the game: still being played, or finished with an
/// optional winner (`None` is reserved for a future draw rule; the
/// standard rules here have no automatic draw, so a finished game
/// always has a winner).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    GameOver { winner: Option<Color> },
}

/// Why a step was rejected by [`CheckersGame::make_step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    /// The game is already over.
    GameOver,
    /// Source or destination is off the board, a light square, or the
    /// source holds no piece of the player to move.
    InvalidSquare,
    /// The source piece belongs to the opponent.
    WrongColor,
    /// Mid-multi-jump: a different piece must continue the jump
    /// sequence (only the jumping piece may move).
    MustContinueJump,
    /// The step is not a legal diagonal step/jump, or a capture is
    /// available and this was not one, or (mid-multi-jump) this is
    /// not a jump.
    IllegalMove,
    /// The destination square is occupied.
    Occupied,
    /// A jump's landing square beyond the jumped piece is off-board
    /// or otherwise not the given destination.
    IllegalJump,
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            MoveError::GameOver => "the game is over",
            MoveError::InvalidSquare => "not a playable dark square with your piece",
            MoveError::WrongColor => "that piece belongs to the other player",
            MoveError::MustContinueJump => "you must continue jumping with the same piece",
            MoveError::IllegalMove => "that move is not legal here (captures are mandatory)",
            MoveError::Occupied => "the destination square is occupied",
            MoveError::IllegalJump => "that jump is not legal",
        };
        write!(f, "{message}")
    }
}

/// What a single successful step did, for front-ends that want
/// feedback (highlights, status messages).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepOutcome {
    /// Square the piece moved from.
    pub from: (usize, usize),
    /// Square the piece moved to.
    pub to: (usize, usize),
    /// Square of the captured piece, when this step was a jump.
    pub captured: Option<(usize, usize)>,
    /// Whether a man was crowned by this step (ends the turn).
    pub crowned: bool,
    /// Whether the same piece must jump again (multi-jump continues;
    /// the turn did not pass).
    pub must_jump_again: bool,
    /// Whether the turn passed to the opponent on this step.
    pub turn_passed: bool,
}

/// A complete legal turn: either one quiet step, or a maximal jump
/// sequence (one or more jumps by the same piece, following the
/// chosen branch to its end). Produced by
/// [`CheckersGame::legal_turns`]; front-ends may instead drive
/// single hops with [`CheckersGame::make_step`] and let the UI keep
/// the jumped piece selected while `must_jump_again` is set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// Squares visited, starting with the source square; length is
    /// `1 + number of hops` (2 for a quiet step or single jump).
    pub path: Vec<(usize, usize)>,
    /// Captured pieces in the order they were jumped.
    pub captures: Vec<(usize, usize)>,
    /// Whether the moving man was crowned at the end of the turn.
    pub crowned: bool,
}

/// Full clone of the mutable game state, used for undo.
#[derive(Clone, Debug)]
struct Snapshot {
    board: [[Option<Piece>; BOARD_SIZE]; BOARD_SIZE],
    current: Color,
    state: GameState,
    moves_made: usize,
    jump_from: Option<(usize, usize)>,
}

#[derive(Clone, Debug)]
pub struct CheckersGame {
    /// `board[file][rank]`; `None` on empty (and all light) squares.
    pub board: [[Option<Piece>; BOARD_SIZE]; BOARD_SIZE],
    /// Whose turn it is (unchanged mid-multi-jump).
    pub current_player: Color,
    /// Playing, or finished with the winner decided.
    pub state: GameState,
    /// Successful steps taken so far (hops, not turns).
    pub moves_made: usize,
    /// Square of the piece that must continue a multi-jump, mid-turn.
    jump_from: Option<(usize, usize)>,
    history: Vec<Snapshot>,
}

/// Whether `(file, rank)` is a dark (playable) square.
pub fn is_dark(file: usize, rank: usize) -> bool {
    (file + rank) % 2 == 1
}

fn in_bounds(file: i32, rank: i32) -> Option<(usize, usize)> {
    if (0..BOARD_SIZE as i32).contains(&file) && (0..BOARD_SIZE as i32).contains(&rank) {
        Some((file as usize, rank as usize))
    } else {
        None
    }
}

/// Diagonal directions a piece may step/jump in: forward only for a
/// man, all four diagonals for a king.
fn directions(piece: Piece) -> [(i32, i32); 4] {
    let forward = piece.color().forward();
    match piece {
        Piece::King(_) => [(1, 1), (1, -1), (-1, 1), (-1, -1)],
        Piece::Man(_) => [(1, forward), (-1, forward), (0, 0), (0, 0)],
    }
}

impl CheckersGame {
    /// Standard starting position: twelve men per side on the dark
    /// squares of the three home ranks, Dark to move.
    pub fn new() -> Self {
        let mut board = [[None; BOARD_SIZE]; BOARD_SIZE];
        for (file, column) in board.iter_mut().enumerate() {
            for (rank, square) in column.iter_mut().enumerate() {
                if !is_dark(file, rank) {
                    continue;
                }
                *square = match rank {
                    0..=2 => Some(Piece::Man(Color::Dark)),
                    5.. => Some(Piece::Man(Color::Light)),
                    _ => None,
                };
            }
        }
        CheckersGame {
            board,
            current_player: Color::Dark,
            state: GameState::Playing,
            moves_made: 0,
            jump_from: None,
            history: Vec::new(),
        }
    }

    /// A game from an explicit board (used by tests and front-ends
    /// that build custom setups). Mid-jump state is cleared, and if
    /// the player to move has no legal turn the position is settled
    /// as a finished game so the state is always consistent.
    pub fn from_board(
        board: [[Option<Piece>; BOARD_SIZE]; BOARD_SIZE],
        current_player: Color,
    ) -> Self {
        let mut game = CheckersGame {
            board,
            current_player,
            state: GameState::Playing,
            moves_made: 0,
            jump_from: None,
            history: Vec::new(),
        };
        game.settle_if_no_moves();
        game
    }

    /// Piece on `(file, rank)`, if it is in bounds.
    pub fn piece_at(&self, square: (usize, usize)) -> Option<Piece> {
        let (file, rank) = square;
        if file < BOARD_SIZE && rank < BOARD_SIZE {
            self.board[file][rank]
        } else {
            None
        }
    }

    /// Number of pieces (men and kings) of `color` on the board.
    pub fn piece_count(&self, color: Color) -> usize {
        self.all_squares()
            .filter(|&sq| self.piece_at(sq).is_some_and(|p| p.color() == color))
            .count()
    }

    /// Number of crowned kings of `color` on the board.
    pub fn king_count(&self, color: Color) -> usize {
        self.all_squares()
            .filter(|&sq| self.piece_at(sq) == Some(Piece::King(color)))
            .count()
    }

    fn all_squares(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..BOARD_SIZE).flat_map(|file| (0..BOARD_SIZE).map(move |rank| (file, rank)))
    }

    /// True once the game has finished.
    pub fn is_game_over(&self) -> bool {
        self.state != GameState::Playing
    }

    /// Winner once the game is over (`None` while playing).
    pub fn winner(&self) -> Option<Color> {
        match self.state {
            GameState::GameOver { winner } => winner,
            GameState::Playing => None,
        }
    }

    /// Square of the piece that must continue a multi-jump, if the
    /// current turn is mid-sequence.
    pub fn jump_from(&self) -> Option<(usize, usize)> {
        self.jump_from
    }

    /// Whether the current player is mid-multi-jump and must jump
    /// again with the same piece.
    pub fn must_jump_again(&self) -> bool {
        self.jump_from.is_some()
    }

    /// Quiet (non-capturing) destinations for the piece on `from`
    /// (empty unless it belongs to `player` and a step is legal there
    /// — captures mandatory rules are applied by callers via
    /// [`legal_steps`](Self::legal_steps)).
    pub fn quiet_dests(&self, from: (usize, usize)) -> Vec<(usize, usize)> {
        let Some(piece) = self.piece_at(from) else {
            return Vec::new();
        };
        directions(piece)
            .iter()
            .filter_map(|&(df, dr)| {
                let to = in_bounds(from.0 as i32 + df, from.1 as i32 + dr)?;
                (self.piece_at(to).is_none()).then_some(to)
            })
            .collect()
    }

    /// Jump destinations (with the captured square) available to the
    /// piece on `from`: `(landing, captured)`.
    pub fn jump_dests(&self, from: (usize, usize)) -> Vec<((usize, usize), (usize, usize))> {
        let Some(piece) = self.piece_at(from) else {
            return Vec::new();
        };
        directions(piece)
            .iter()
            .filter_map(|&(df, dr)| {
                let mid = in_bounds(from.0 as i32 + df, from.1 as i32 + dr)?;
                let victim = self.piece_at(mid)?;
                if victim.color() == piece.color() {
                    return None;
                }
                let to = in_bounds(mid.0 as i32 + df, mid.1 as i32 + dr)?;
                (self.piece_at(to).is_none()).then_some((to, mid))
            })
            .collect()
    }

    /// All single hops (steps or jumps) `from` may make right now,
    /// as destinations. Honors mandatory captures for the whole side
    /// and, mid-multi-jump, restricts to the jumping piece's jumps.
    /// Returns `(to, captured)` pairs.
    pub fn legal_steps_from(&self, from: Square) -> Vec<Hop> {
        if self.is_game_over() {
            return Vec::new();
        }
        if let Some(jumping) = self.jump_from {
            if from != jumping {
                return Vec::new();
            }
            return self
                .jump_dests(from)
                .into_iter()
                .map(|(to, mid)| (to, Some(mid)))
                .collect();
        }
        let Some(piece) = self.piece_at(from) else {
            return Vec::new();
        };
        if piece.color() != self.current_player {
            return Vec::new();
        }
        self.legal_steps()
            .into_iter()
            .filter(|(src, _)| *src == from)
            .map(|(_, dest)| dest)
            .collect()
    }

    /// Every legal single hop for the player to move, as
    /// `(from, (to, captured))`. When any capture exists anywhere,
    /// only captures are returned (jumping is mandatory); mid-jump it
    /// is only the jumping piece's continuations.
    pub fn legal_steps(&self) -> Vec<(Square, Hop)> {
        if self.is_game_over() {
            return Vec::new();
        }
        if let Some(jumping) = self.jump_from {
            return self
                .jump_dests(jumping)
                .into_iter()
                .map(|(to, mid)| (jumping, (to, Some(mid))))
                .collect();
        }
        let captures: Vec<_> = self
            .own_squares(self.current_player)
            .flat_map(|from| {
                self.jump_dests(from)
                    .into_iter()
                    .map(move |(to, mid)| (from, (to, Some(mid))))
            })
            .collect();
        if !captures.is_empty() {
            return captures;
        }
        self.own_squares(self.current_player)
            .flat_map(|from| {
                self.quiet_dests(from)
                    .into_iter()
                    .map(move |to| (from, (to, None)))
            })
            .collect()
    }

    /// All complete legal turns for `player` (the player to move —
    /// `player` is checked against `current_player` only implicitly
    /// by listing that side's turns; callers pass
    /// `game.current_player`). A turn is one quiet step or a maximal
    /// jump sequence for one piece: when a piece may jump, every
    /// maximal continuation of every first jump is a distinct turn,
    /// and no shorter prefix is offered (the chosen sequence must be
    /// completed).
    pub fn legal_turns(&self) -> Vec<Turn> {
        if self.is_game_over() || self.must_jump_again() {
            return Vec::new();
        }
        let jump_turns: Vec<Turn> = self
            .own_squares(self.current_player)
            .flat_map(|from| self.jump_sequences(from))
            .collect();
        if !jump_turns.is_empty() {
            return jump_turns;
        }
        self.own_squares(self.current_player)
            .flat_map(|from| {
                self.quiet_dests(from).into_iter().map(move |to| Turn {
                    path: vec![from, to],
                    captures: Vec::new(),
                    crowned: self
                        .piece_at(from)
                        .is_some_and(|p| !p.is_king() && to.1 == p.color().crown_rank()),
                })
            })
            .collect()
    }

    /// Every maximal jump sequence starting with the piece on
    /// `from` (empty when it cannot jump at all).
    fn jump_sequences(&self, from: (usize, usize)) -> Vec<Turn> {
        let Some(piece) = self.piece_at(from) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut path = vec![from];
        self.extend_jump_sequence(piece, from, &mut path, &mut Vec::new(), &mut out);
        out
    }

    /// Depth-first search over jump continuations on a scratch copy:
    /// at each landing, either crowning ends the turn or branch over
    /// every next jump; a sequence is recorded only at a dead end (no
    /// further jumps) or at crowning, never mid-sequence. `piece` is
    /// the moving piece throughout (`self` changes as hops are
    /// applied on clones), so kingship/colour stay correct even
    /// after the piece has advanced.
    fn extend_jump_sequence(
        &self,
        piece: Piece,
        at: (usize, usize),
        path: &mut Vec<(usize, usize)>,
        captures: &mut Vec<(usize, usize)>,
        out: &mut Vec<Turn>,
    ) {
        let jumps = self.jump_dests(at);
        if jumps.is_empty() {
            if path.len() > 1 {
                out.push(Turn {
                    path: path.clone(),
                    captures: captures.clone(),
                    crowned: false,
                });
            }
            return;
        }
        for (to, mid) in jumps {
            let crowned_now = !piece.is_king() && to.1 == piece.color().crown_rank();
            path.push(to);
            captures.push(mid);
            if crowned_now {
                out.push(Turn {
                    path: path.clone(),
                    captures: captures.clone(),
                    crowned: true,
                });
            } else {
                // Apply the hop on a clone so deeper branches see the
                // captured piece gone and the mover advanced.
                let mut next = self.clone();
                next.apply_hop_unchecked(at, to, Some(mid));
                next.extend_jump_sequence(piece, to, path, captures, out);
            }
            path.pop();
            captures.pop();
        }
    }

    /// Make one hop (a quiet step, or one jump of a possibly
    /// multi-jump turn) from `from` to `to` for the player to move.
    /// This is the stepwise primitive front-ends drive: when the
    /// outcome's `must_jump_again` is set the same piece must jump
    /// again and the turn has not passed; when `turn_passed` is set
    /// the opponent moves next (or the game has ended). On failure
    /// the game is left untouched and the reason is a
    /// [`MoveError`].
    pub fn make_step(
        &mut self,
        from: (usize, usize),
        to: (usize, usize),
    ) -> Result<StepOutcome, MoveError> {
        self.check_step(from, to)?;
        self.push_snapshot();

        let piece = self
            .piece_at(from)
            .unwrap_or(Piece::Man(self.current_player));
        let captured = self.capture_square(from, to);
        self.apply_hop_unchecked(from, to, captured);

        let crowned_now = !piece.is_king() && to.1 == piece.color().crown_rank();
        if crowned_now {
            self.board[to.0][to.1] = Some(piece.crowned());
        }
        self.moves_made += 1;

        let must_jump_again = captured.is_some() && !crowned_now && !self.jump_dests(to).is_empty();
        self.jump_from = if must_jump_again { Some(to) } else { None };
        let turn_passed = !must_jump_again;

        if turn_passed {
            self.current_player = self.current_player.opponent();
            self.settle_if_no_moves();
        }

        Ok(StepOutcome {
            from,
            to,
            captured,
            crowned: crowned_now,
            must_jump_again,
            turn_passed,
        })
    }

    /// Play a complete [`Turn`] (from [`legal_turns`]) as its hops,
    /// returning the final step's outcome description. Validates by
    /// replaying each hop through [`make_step`]-equivalent checks in
    /// order; on any invalid hop the game is rolled back via undo
    /// snapshots is *not* attempted — callers should pass turns from
    /// `legal_turns` (or an error is returned before mutating, by
    /// pre-validating the whole path on a clone).
    pub fn make_turn(&mut self, turn: &Turn) -> Result<StepOutcome, MoveError> {
        if turn.path.len() < 2 {
            return Err(MoveError::IllegalMove);
        }
        // Pre-validate the whole path on a clone so a bad turn
        // leaves the real game untouched.
        let mut probe = self.clone();
        for hop in turn.path.windows(2) {
            probe.make_step(hop[0], hop[1])?;
        }
        let mut last = None;
        for hop in turn.path.windows(2) {
            last = Some(self.make_step(hop[0], hop[1])?);
        }
        last.ok_or(MoveError::IllegalMove)
    }

    /// Validate one hop without changing anything.
    fn check_step(&self, from: (usize, usize), to: (usize, usize)) -> Result<(), MoveError> {
        if self.is_game_over() {
            return Err(MoveError::GameOver);
        }
        if from.0 >= BOARD_SIZE
            || from.1 >= BOARD_SIZE
            || to.0 >= BOARD_SIZE
            || to.1 >= BOARD_SIZE
            || !is_dark(from.0, from.1)
            || !is_dark(to.0, to.1)
        {
            return Err(MoveError::InvalidSquare);
        }
        let piece = self.piece_at(from).ok_or(MoveError::InvalidSquare)?;
        if piece.color() != self.current_player {
            return Err(MoveError::WrongColor);
        }
        if self.piece_at(to).is_some() {
            return Err(MoveError::Occupied);
        }
        if let Some(jumping) = self.jump_from {
            if from != jumping {
                return Err(MoveError::MustContinueJump);
            }
            if self.capture_square(from, to).is_none() {
                return Err(MoveError::IllegalMove);
            }
            return Ok(());
        }
        // Not mid-jump: legal hops come from legal_steps (which
        // enforces mandatory capture for the whole side).
        let wanted_capture = self.capture_square(from, to);
        let df = to.0 as i32 - from.0 as i32;
        let dr = to.1 as i32 - from.1 as i32;
        if !matches!((df.abs(), dr.abs()), (1, 1) | (2, 2)) {
            return Err(MoveError::IllegalMove);
        }
        if (df.abs(), dr.abs()) == (1, 1) {
            if !directions(piece).contains(&(df.signum(), dr.signum())) {
                return Err(MoveError::IllegalMove);
            }
            if self.any_capture(self.current_player) {
                return Err(MoveError::IllegalMove);
            }
            return Ok(());
        }
        // (2,2): a jump shape.
        if !directions(piece).contains(&(df.signum(), dr.signum())) {
            return Err(MoveError::IllegalMove);
        }
        match wanted_capture {
            Some(mid)
                if self
                    .piece_at(mid)
                    .is_some_and(|p| p.color() != piece.color()) =>
            {
                Ok(())
            }
            _ => Err(MoveError::IllegalJump),
        }
    }

    /// The square jumped over by a `(from -> to)` hop, when it is a
    /// two-square diagonal hop.
    fn capture_square(&self, from: (usize, usize), to: (usize, usize)) -> Option<(usize, usize)> {
        let df = to.0 as i32 - from.0 as i32;
        let dr = to.1 as i32 - from.1 as i32;
        if (df.abs(), dr.abs()) != (2, 2) {
            return None;
        }
        in_bounds(from.0 as i32 + df.signum(), from.1 as i32 + dr.signum())
    }

    /// Move the piece at `from` to `to`, removing any captured piece
    /// at `mid`. Caller has validated the hop.
    fn apply_hop_unchecked(
        &mut self,
        from: (usize, usize),
        to: (usize, usize),
        mid: Option<(usize, usize)>,
    ) {
        let piece = self.board[from.0][from.1].take();
        self.board[to.0][to.1] = piece;
        if let Some((mf, mr)) = mid {
            self.board[mf][mr] = None;
        }
    }

    /// Whether `color` has any jump available right now.
    fn any_capture(&self, color: Color) -> bool {
        self.own_squares(color)
            .any(|sq| !self.jump_dests(sq).is_empty())
    }

    /// Squares holding a piece of `color`.
    fn own_squares(&self, color: Color) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.all_squares()
            .filter(move |&sq| self.piece_at(sq).is_some_and(|p| p.color() == color))
    }

    /// End the game if the player to move has no legal turn (no
    /// pieces, or completely blocked): the other colour wins.
    fn settle_if_no_moves(&mut self) {
        if self.is_game_over() {
            return;
        }
        if self.legal_turns().is_empty() {
            self.state = GameState::GameOver {
                winner: Some(self.current_player.opponent()),
            };
        }
    }

    fn push_snapshot(&mut self) {
        self.history.push(Snapshot {
            board: self.board,
            current: self.current_player,
            state: self.state,
            moves_made: self.moves_made,
            jump_from: self.jump_from,
        });
    }

    /// Undo the last step, restoring the exact prior position
    /// (including turn, mid-jump state and move count). Returns
    /// `false` when there is nothing to undo.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(snapshot) => {
                self.board = snapshot.board;
                self.current_player = snapshot.current;
                self.state = snapshot.state;
                self.moves_made = snapshot.moves_made;
                self.jump_from = snapshot.jump_from;
                true
            }
            None => false,
        }
    }
}

impl Default for CheckersGame {
    fn default() -> Self {
        CheckersGame::new()
    }
}
