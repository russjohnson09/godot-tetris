//! Chess rules: full standard move generation (including
//! castling, en passant and promotion), check/checkmate/stalemate
//! detection, the fifty-move rule, insufficient-material and
//! threefold-repetition draws, and undo.
//!
//! Coordinates are `(file, rank)` with files `0..8` = a..h and
//! ranks `0..8` from Black's back rank (rank 8) at the top to
//! White's back rank (rank 1) at the bottom — so White pawns start
//! on rank index 6 and move toward index 0, Black pawns start on
//! index 1 and move toward index 7. Algebraic square names are
//! `file letter + (8 - rank index)`, e.g. index `(4, 6)` is `e2`.

use std::collections::HashMap;

/// Board dimension.
pub const BOARD_SIZE: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opponent(&self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Color::White => "White",
            Color::Black => "Black",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl PieceKind {
    /// Material value used by the AI (king is priceless).
    pub fn value(self) -> i32 {
        match self {
            PieceKind::Pawn => 100,
            PieceKind::Knight => 320,
            PieceKind::Bishop => 330,
            PieceKind::Rook => 500,
            PieceKind::Queen => 900,
            PieceKind::King => 20_000,
        }
    }
    /// Algebraic letter (`'P'` for pawns in coordinate notation).
    pub fn letter(self) -> char {
        match self {
            PieceKind::Pawn => 'P',
            PieceKind::Knight => 'N',
            PieceKind::Bishop => 'B',
            PieceKind::Rook => 'R',
            PieceKind::Queen => 'Q',
            PieceKind::King => 'K',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: PieceKind,
    pub color: Color,
}

impl Piece {
    pub fn new(kind: PieceKind, color: Color) -> Piece {
        Piece { kind, color }
    }
}

/// A move between two squares, with an optional promotion kind.
/// Promotion moves to the last rank are generated once per choice
/// (Queen/Rook/Bishop/Knight); front-ends that do not offer a
/// choice can simply pick the queen move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: (usize, usize),
    pub to: (usize, usize),
    pub promotion: Option<PieceKind>,
}

impl Move {
    pub fn new(from: (usize, usize), to: (usize, usize)) -> Move {
        Move {
            from,
            to,
            promotion: None,
        }
    }
    pub fn promotion(from: (usize, usize), to: (usize, usize), kind: PieceKind) -> Move {
        Move {
            from,
            to,
            promotion: Some(kind),
        }
    }
    /// Coordinate notation, e.g. `e2e4`, `e7e8q`, `e1g1` (castle).
    pub fn to_coordinate(&self) -> String {
        let mut s = format!("{}{}{}", square_name(self.from), square_name(self.to), "");
        if let Some(kind) = self.promotion {
            s.push(kind.letter().to_ascii_lowercase());
        }
        s
    }
}

pub fn square_name(square: (usize, usize)) -> String {
    let file = (b'a' + square.0 as u8) as char;
    format!("{file}{}", 8 - square.1)
}

/// Castling rights still available.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CastlingRights {
    pub white_kingside: bool,
    pub white_queenside: bool,
    pub black_kingside: bool,
    pub black_queenside: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawReason {
    FiftyMoveRule,
    InsufficientMaterial,
    ThreefoldRepetition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Playing,
    Checkmate(Color),
    Stalemate,
    Draw(DrawReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveError {
    GameOver,
    NoPieceAtFrom,
    WrongColor,
    IllegalMove,
}

impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MoveError::GameOver => write!(f, "the game is over"),
            MoveError::NoPieceAtFrom => write!(f, "there is no piece on the from-square"),
            MoveError::WrongColor => write!(f, "that piece belongs to the opponent"),
            MoveError::IllegalMove => write!(f, "that move is not legal in this position"),
        }
    }
}
impl std::error::Error for MoveError {}

type Board = [[Option<Piece>; BOARD_SIZE]; BOARD_SIZE];

/// Full chess game state.
#[derive(Clone)]
pub struct ChessGame {
    board: Board,
    pub current_player: Color,
    castling: CastlingRights,
    /// Square a pawn may capture en passant onto (the square behind
    /// a pawn that just double-moved), if any.
    en_passant: Option<(usize, usize)>,
    pub halfmove_clock: u32,
    pub fullmove_number: u32,
    status: GameStatus,
    position_counts: HashMap<String, u32>,
    history: Vec<Snapshot>,
}

#[derive(Clone)]
struct Snapshot {
    board: Board,
    current_player: Color,
    castling: CastlingRights,
    en_passant: Option<(usize, usize)>,
    halfmove_clock: u32,
    fullmove_number: u32,
    status: GameStatus,
    position_counts: HashMap<String, u32>,
}

impl ChessGame {
    /// Standard starting position, White to move.
    pub fn new() -> ChessGame {
        let back_rank = [
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
            PieceKind::Bishop,
            PieceKind::Knight,
            PieceKind::Rook,
        ];
        let mut board: Board = [[None; BOARD_SIZE]; BOARD_SIZE];
        for file in 0..BOARD_SIZE {
            board[0][file] = Some(Piece::new(back_rank[file], Color::Black));
            board[1][file] = Some(Piece::new(PieceKind::Pawn, Color::Black));
            board[6][file] = Some(Piece::new(PieceKind::Pawn, Color::White));
            board[7][file] = Some(Piece::new(back_rank[file], Color::White));
        }
        let mut game = ChessGame {
            board,
            current_player: Color::White,
            castling: CastlingRights {
                white_kingside: true,
                white_queenside: true,
                black_kingside: true,
                black_queenside: true,
            },
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
            status: GameStatus::Playing,
            position_counts: HashMap::new(),
            history: Vec::new(),
        };
        game.record_position();
        game
    }

    /// Build a position from a piece list `(file, rank, kind, color)`.
    /// Castling/en-passant/clock state defaults to none/zero unless
    /// set with the `with_*` builders. Status is recomputed.
    pub fn from_position(
        pieces: &[(usize, usize, PieceKind, Color)],
        current_player: Color,
    ) -> ChessGame {
        let mut board: Board = [[None; BOARD_SIZE]; BOARD_SIZE];
        for &(file, rank, kind, color) in pieces {
            board[rank][file] = Some(Piece::new(kind, color));
        }
        let mut game = ChessGame {
            board,
            current_player,
            castling: CastlingRights::default(),
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
            status: GameStatus::Playing,
            position_counts: HashMap::new(),
            history: Vec::new(),
        };
        game.record_position();
        game.refresh_status();
        game
    }

    pub fn with_castling(mut self, castling: CastlingRights) -> ChessGame {
        self.castling = castling;
        self
    }
    pub fn with_en_passant(mut self, square: Option<(usize, usize)>) -> ChessGame {
        self.en_passant = square;
        self
    }
    pub fn castling_rights(&self) -> CastlingRights {
        self.castling
    }
    pub fn en_passant_square(&self) -> Option<(usize, usize)> {
        self.en_passant
    }

    pub fn piece_at(&self, file: usize, rank: usize) -> Option<Piece> {
        self.board[rank][file]
    }
    pub fn status(&self) -> GameStatus {
        self.status
    }
    pub fn is_game_over(&self) -> bool {
        self.status != GameStatus::Playing
    }
    /// Winner, if the game ended in checkmate.
    pub fn winner(&self) -> Option<Color> {
        match self.status {
            GameStatus::Checkmate(color) => Some(color),
            _ => None,
        }
    }

    /// Forsyth–Edwards Notation for this position, e.g.
    /// `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1`
    /// at the start. This is the interchange format external UCI
    /// engines expect (see `docs/AI_LIBRARIES.MD`), so front-ends
    /// can hand the position to a library-backed engine without
    /// converting through this crate's types.
    pub fn to_fen(&self) -> String {
        let mut fen = String::new();
        for rank in 0..BOARD_SIZE {
            let mut empty = 0u8;
            for file in 0..BOARD_SIZE {
                match self.board[rank][file] {
                    None => empty += 1,
                    Some(piece) => {
                        if empty > 0 {
                            fen.push_str(&empty.to_string());
                            empty = 0;
                        }
                        let letter = piece.kind.letter();
                        fen.push(if piece.color == Color::White {
                            letter
                        } else {
                            letter.to_ascii_lowercase()
                        });
                    }
                }
            }
            if empty > 0 {
                fen.push_str(&empty.to_string());
            }
            if rank + 1 < BOARD_SIZE {
                fen.push('/');
            }
        }
        fen.push(' ');
        fen.push(match self.current_player {
            Color::White => 'w',
            Color::Black => 'b',
        });
        fen.push(' ');
        let c = self.castling;
        let mut castling = String::new();
        if c.white_kingside {
            castling.push('K');
        }
        if c.white_queenside {
            castling.push('Q');
        }
        if c.black_kingside {
            castling.push('k');
        }
        if c.black_queenside {
            castling.push('q');
        }
        fen.push_str(if castling.is_empty() { "-" } else { &castling });
        fen.push(' ');
        match self.en_passant {
            Some(square) => fen.push_str(&square_name(square)),
            None => fen.push('-'),
        }
        fen.push_str(&format!(
            " {} {}",
            self.halfmove_clock, self.fullmove_number
        ));
        fen
    }

    fn snapshot(&mut self) {
        self.history.push(Snapshot {
            board: self.board,
            current_player: self.current_player,
            castling: self.castling,
            en_passant: self.en_passant,
            halfmove_clock: self.halfmove_clock,
            fullmove_number: self.fullmove_number,
            status: self.status,
            position_counts: self.position_counts.clone(),
        });
    }

    /// Restore the state before the last move.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(s) => {
                self.board = s.board;
                self.current_player = s.current_player;
                self.castling = s.castling;
                self.en_passant = s.en_passant;
                self.halfmove_clock = s.halfmove_clock;
                self.fullmove_number = s.fullmove_number;
                self.status = s.status;
                self.position_counts = s.position_counts;
                true
            }
            None => false,
        }
    }

    fn record_position(&mut self) {
        let key = self.position_key();
        *self.position_counts.entry(key).or_insert(0) += 1;
    }

    fn position_key(&self) -> String {
        let mut key = String::with_capacity(72);
        for rank in 0..BOARD_SIZE {
            for file in 0..BOARD_SIZE {
                match self.board[rank][file] {
                    None => key.push('.'),
                    Some(p) => {
                        let letter = p.kind.letter();
                        key.push(if p.color == Color::White {
                            letter
                        } else {
                            letter.to_ascii_lowercase()
                        });
                    }
                }
            }
        }
        key.push(match self.current_player {
            Color::White => 'w',
            Color::Black => 'b',
        });
        let c = self.castling;
        key.push(if c.white_kingside { 'K' } else { '-' });
        key.push(if c.white_queenside { 'Q' } else { '-' });
        key.push(if c.black_kingside { 'k' } else { '-' });
        key.push(if c.black_queenside { 'q' } else { '-' });
        match self.en_passant {
            // Repetition keys normally ignore a bare en-passant
            // target with no legal capture; either way this is
            // consistent within this implementation.
            Some((f, r)) => {
                key.push_str(&square_name((f, r)));
            }
            None => key.push('-'),
        }
        key
    }

    fn king_square(&self, color: Color) -> Option<(usize, usize)> {
        for rank in 0..BOARD_SIZE {
            for file in 0..BOARD_SIZE {
                if self.board[rank][file] == Some(Piece::new(PieceKind::King, color)) {
                    return Some((file, rank));
                }
            }
        }
        None
    }

    pub fn in_check(&self, color: Color) -> bool {
        match self.king_square(color) {
            Some((f, r)) => self.is_square_attacked(f, r, color.opponent()),
            None => false,
        }
    }

    /// Whether `by_color` attacks square `(file, rank)`.
    pub fn is_square_attacked(&self, file: usize, rank: usize, by_color: Color) -> bool {
        let at = |f: i32, r: i32| -> Option<Piece> {
            if (0..8).contains(&f) && (0..8).contains(&r) {
                self.board[r as usize][f as usize]
            } else {
                None
            }
        };
        // Pawns: a white pawn attacks from rank+1 (it moves toward
        // decreasing rank), a black pawn from rank-1.
        let pawn_rank = match by_color {
            Color::White => rank as i32 + 1,
            Color::Black => rank as i32 - 1,
        };
        for df in [-1, 1] {
            if at(file as i32 + df, pawn_rank) == Some(Piece::new(PieceKind::Pawn, by_color)) {
                return true;
            }
        }
        // Knights and kings.
        for &(df, dr) in &[
            (1, 2),
            (2, 1),
            (2, -1),
            (1, -2),
            (-1, -2),
            (-2, -1),
            (-2, 1),
            (-1, 2),
        ] {
            if at(file as i32 + df, rank as i32 + dr)
                == Some(Piece::new(PieceKind::Knight, by_color))
            {
                return true;
            }
        }
        for df in -1..=1 {
            for dr in -1..=1 {
                if df == 0 && dr == 0 {
                    continue;
                }
                if at(file as i32 + df, rank as i32 + dr)
                    == Some(Piece::new(PieceKind::King, by_color))
                {
                    return true;
                }
            }
        }
        // Sliding pieces.
        let rays: [(i32, i32, PieceKind, PieceKind); 8] = [
            (1, 0, PieceKind::Rook, PieceKind::Queen),
            (-1, 0, PieceKind::Rook, PieceKind::Queen),
            (0, 1, PieceKind::Rook, PieceKind::Queen),
            (0, -1, PieceKind::Rook, PieceKind::Queen),
            (1, 1, PieceKind::Bishop, PieceKind::Queen),
            (1, -1, PieceKind::Bishop, PieceKind::Queen),
            (-1, 1, PieceKind::Bishop, PieceKind::Queen),
            (-1, -1, PieceKind::Bishop, PieceKind::Queen),
        ];
        for (df, dr, straight, diagonal) in rays {
            let (mut f, mut r) = (file as i32 + df, rank as i32 + dr);
            while (0..8).contains(&f) && (0..8).contains(&r) {
                match at(f, r) {
                    None => {
                        f += df;
                        r += dr;
                    }
                    Some(p) => {
                        if p.color == by_color
                            && (p.kind == straight
                                || p.kind == diagonal
                                || p.kind == PieceKind::King
                                    && (f - file as i32).abs() <= 1
                                    && (r - rank as i32).abs() <= 1)
                        {
                            return true;
                        }
                        break;
                    }
                }
            }
        }
        false
    }
    fn pseudo_moves_from(&self, file: usize, rank: usize) -> Vec<Move> {
        let Some(piece) = self.board[rank][file] else {
            return Vec::new();
        };
        let opponent = piece.color.opponent();
        let from = (file, rank);
        let mut moves = Vec::new();
        let add_step = |to_file: i32, to_rank: i32, moves: &mut Vec<Move>| {
            if !(0..8).contains(&to_file) || !(0..8).contains(&to_rank) {
                return;
            }
            let (tf, tr) = (to_file as usize, to_rank as usize);
            match self.board[tr][tf] {
                Some(p) if p.color == piece.color => {}
                _ => moves.push(Move::new(from, (tf, tr))),
            }
        };
        match piece.kind {
            PieceKind::Pawn => {
                let (dir, start_rank, promo_rank): (i32, usize, usize) = match piece.color {
                    Color::White => (-1, 6, 0),
                    Color::Black => (1, 1, 7),
                };
                let push_pawn = |to: (usize, usize), moves: &mut Vec<Move>| {
                    if to.1 == promo_rank {
                        for kind in [
                            PieceKind::Queen,
                            PieceKind::Rook,
                            PieceKind::Bishop,
                            PieceKind::Knight,
                        ] {
                            moves.push(Move::promotion(from, to, kind));
                        }
                    } else {
                        moves.push(Move::new(from, to));
                    }
                };
                let one_rank = rank as i32 + dir;
                if (0..8).contains(&one_rank) && self.board[one_rank as usize][file].is_none() {
                    push_pawn((file, one_rank as usize), &mut moves);
                    let two_rank = rank as i32 + 2 * dir;
                    if rank == start_rank && self.board[two_rank as usize][file].is_none() {
                        moves.push(Move::new(from, (file, two_rank as usize)));
                    }
                }
                for df in [-1, 1] {
                    let tf = file as i32 + df;
                    let tr = rank as i32 + dir;
                    if !(0..8).contains(&tf) || !(0..8).contains(&tr) {
                        continue;
                    }
                    let target = (tf as usize, tr as usize);
                    let is_capture =
                        self.board[target.1][target.0].is_some_and(|p| p.color == opponent);
                    if is_capture || self.en_passant == Some(target) {
                        push_pawn(target, &mut moves);
                    }
                }
            }
            PieceKind::Knight => {
                for &(df, dr) in &[
                    (1, 2),
                    (2, 1),
                    (2, -1),
                    (1, -2),
                    (-1, -2),
                    (-2, -1),
                    (-2, 1),
                    (-1, 2),
                ] {
                    add_step(file as i32 + df, rank as i32 + dr, &mut moves);
                }
            }
            PieceKind::King => {
                for df in -1..=1 {
                    for dr in -1..=1 {
                        if df != 0 || dr != 0 {
                            add_step(file as i32 + df, rank as i32 + dr, &mut moves);
                        }
                    }
                }
                moves.extend(self.castling_moves(piece.color, from));
            }
            PieceKind::Bishop | PieceKind::Rook | PieceKind::Queen => {
                let mut dirs: Vec<(i32, i32)> = Vec::new();
                if piece.kind != PieceKind::Bishop {
                    dirs.extend([(1, 0), (-1, 0), (0, 1), (0, -1)]);
                }
                if piece.kind != PieceKind::Rook {
                    dirs.extend([(1, 1), (1, -1), (-1, 1), (-1, -1)]);
                }
                for (df, dr) in dirs {
                    let (mut f, mut r) = (file as i32 + df, rank as i32 + dr);
                    while (0..8).contains(&f) && (0..8).contains(&r) {
                        match self.board[r as usize][f as usize] {
                            None => moves.push(Move::new(from, (f as usize, r as usize))),
                            Some(p) => {
                                if p.color == opponent {
                                    moves.push(Move::new(from, (f as usize, r as usize)));
                                }
                                break;
                            }
                        }
                        f += df;
                        r += dr;
                    }
                }
            }
        }
        moves
    }

    fn castling_moves(&self, color: Color, king_from: (usize, usize)) -> Vec<Move> {
        let home_rank = match color {
            Color::White => 7,
            Color::Black => 0,
        };
        if king_from != (4, home_rank) {
            return Vec::new();
        }
        let empty = |f: usize| self.board[home_rank][f].is_none();
        let attacked = |f: usize| self.is_square_attacked(f, home_rank, color.opponent());
        let rook_at =
            |f: usize| self.board[home_rank][f] == Some(Piece::new(PieceKind::Rook, color));
        let (kingside, queenside) = match color {
            Color::White => (self.castling.white_kingside, self.castling.white_queenside),
            Color::Black => (self.castling.black_kingside, self.castling.black_queenside),
        };
        let mut moves = Vec::new();
        if kingside
            && rook_at(7)
            && empty(5)
            && empty(6)
            && !attacked(4)
            && !attacked(5)
            && !attacked(6)
        {
            moves.push(Move::new(king_from, (6, home_rank)));
        }
        if queenside
            && rook_at(0)
            && empty(1)
            && empty(2)
            && empty(3)
            && !attacked(4)
            && !attacked(3)
            && !attacked(2)
        {
            moves.push(Move::new(king_from, (2, home_rank)));
        }
        moves
    }

    fn apply_on_board(board: &mut Board, mv: Move, en_passant: Option<(usize, usize)>) {
        let piece = board[mv.from.1][mv.from.0].expect("move from occupied square");
        board[mv.from.1][mv.from.0] = None;
        // En-passant capture: the captured pawn sits beside the mover.
        if piece.kind == PieceKind::Pawn
            && en_passant == Some(mv.to)
            && mv.from.0 != mv.to.0
            && board[mv.to.1][mv.to.0].is_none()
        {
            board[mv.from.1][mv.to.0] = None;
        }
        let placed = match (piece.kind, mv.promotion) {
            (PieceKind::Pawn, Some(kind)) => Piece::new(kind, piece.color),
            _ => piece,
        };
        board[mv.to.1][mv.to.0] = Some(placed);
        // Castling rook swing.
        if piece.kind == PieceKind::King && mv.from.0.abs_diff(mv.to.0) == 2 {
            let rank = mv.from.1;
            let (rook_from, rook_to) = if mv.to.0 == 6 { (7, 5) } else { (0, 3) };
            board[rank][rook_to] = board[rank][rook_from].take();
        }
    }

    fn leaves_king_in_check(&self, mv: Move) -> bool {
        let mut board = self.board;
        Self::apply_on_board(&mut board, mv, self.en_passant);
        let probe = ChessGame {
            board,
            current_player: self.current_player,
            castling: self.castling,
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
            status: GameStatus::Playing,
            position_counts: HashMap::new(),
            history: Vec::new(),
        };
        probe.in_check(self.current_player)
    }

    /// Fully legal moves for the piece on `(file, rank)` (empty if
    /// it is not the side to move's piece).
    pub fn legal_moves_from(&self, file: usize, rank: usize) -> Vec<Move> {
        match self.board[rank][file] {
            Some(p) if p.color == self.current_player => {}
            _ => return Vec::new(),
        }
        self.pseudo_moves_from(file, rank)
            .into_iter()
            .filter(|&m| !self.leaves_king_in_check(m))
            .collect()
    }

    /// All legal moves for the side to move.
    pub fn legal_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        for rank in 0..BOARD_SIZE {
            for file in 0..BOARD_SIZE {
                moves.extend(self.legal_moves_from(file, rank));
            }
        }
        moves
    }

    pub fn has_legal_moves(&self) -> bool {
        for rank in 0..BOARD_SIZE {
            for file in 0..BOARD_SIZE {
                if !self.legal_moves_from(file, rank).is_empty() {
                    return true;
                }
            }
        }
        false
    }

    /// Material balance in centipawns from `color`'s perspective
    /// (own non-king pieces minus the opponent's) — for the AI.
    pub fn material_balance(&self, color: Color) -> i32 {
        let mut score = 0;
        for rank in 0..BOARD_SIZE {
            for file in 0..BOARD_SIZE {
                if let Some(p) = self.board[rank][file] {
                    if p.kind == PieceKind::King {
                        continue;
                    }
                    if p.color == color {
                        score += p.kind.value();
                    } else {
                        score -= p.kind.value();
                    }
                }
            }
        }
        score
    }

    /// Play a legal move; returns it unchanged for chaining/logging.
    pub fn make_move(&mut self, mv: Move) -> Result<Move, MoveError> {
        if self.is_game_over() {
            return Err(MoveError::GameOver);
        }
        let piece = self
            .piece_at(mv.from.0, mv.from.1)
            .ok_or(MoveError::NoPieceAtFrom)?;
        if piece.color != self.current_player {
            return Err(MoveError::WrongColor);
        }
        if !self.legal_moves_from(mv.from.0, mv.from.1).contains(&mv) {
            return Err(MoveError::IllegalMove);
        }
        self.snapshot();
        let captured = self.board[mv.to.1][mv.to.0].is_some()
            || (piece.kind == PieceKind::Pawn
                && self.en_passant == Some(mv.to)
                && mv.from.0 != mv.to.0);
        Self::apply_on_board(&mut self.board, mv, self.en_passant);

        // Castling rights.
        let mut rights = self.castling;
        let clear_rook_right = |rights: &mut CastlingRights, square: (usize, usize)| match square {
            (7, 7) => rights.white_kingside = false,
            (0, 7) => rights.white_queenside = false,
            (7, 0) => rights.black_kingside = false,
            (0, 0) => rights.black_queenside = false,
            _ => {}
        };
        match piece.color {
            Color::White if piece.kind == PieceKind::King => {
                rights.white_kingside = false;
                rights.white_queenside = false;
            }
            Color::Black if piece.kind == PieceKind::King => {
                rights.black_kingside = false;
                rights.black_queenside = false;
            }
            _ => {
                clear_rook_right(&mut rights, mv.from);
                clear_rook_right(&mut rights, mv.to);
            }
        }
        self.castling = rights;

        // En-passant target for the next move only.
        self.en_passant = if piece.kind == PieceKind::Pawn && mv.from.1.abs_diff(mv.to.1) == 2 {
            let dir: i32 = match piece.color {
                Color::White => -1,
                Color::Black => 1,
            };
            Some((mv.from.0, (mv.from.1 as i32 + dir) as usize))
        } else {
            None
        };

        if piece.kind == PieceKind::Pawn || captured {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }
        if self.current_player == Color::Black {
            self.fullmove_number += 1;
        }
        self.current_player = self.current_player.opponent();
        self.record_position();
        self.refresh_status();
        Ok(mv)
    }

    fn refresh_status(&mut self) {
        if !self.has_legal_moves() {
            self.status = if self.in_check(self.current_player) {
                GameStatus::Checkmate(self.current_player.opponent())
            } else {
                GameStatus::Stalemate
            };
            return;
        }
        if self.insufficient_material() {
            self.status = GameStatus::Draw(DrawReason::InsufficientMaterial);
        } else if self.halfmove_clock >= 100 {
            self.status = GameStatus::Draw(DrawReason::FiftyMoveRule);
        } else if self
            .position_counts
            .get(&self.position_key())
            .copied()
            .unwrap_or(0)
            >= 3
        {
            self.status = GameStatus::Draw(DrawReason::ThreefoldRepetition);
        } else {
            self.status = GameStatus::Playing;
        }
    }

    fn insufficient_material(&self) -> bool {
        let mut minors: Vec<(PieceKind, usize)> = Vec::new();
        for rank in 0..BOARD_SIZE {
            for file in 0..BOARD_SIZE {
                if let Some(p) = self.board[rank][file] {
                    match p.kind {
                        PieceKind::Pawn | PieceKind::Rook | PieceKind::Queen => {
                            return false;
                        }
                        PieceKind::King => {}
                        kind => minors.push((kind, (file + rank) % 2)),
                    }
                }
            }
        }
        if minors.len() <= 1 {
            return true;
        }
        // All bishops on the same colour complex cannot mate.
        minors.iter().all(|&(kind, _)| kind == PieceKind::Bishop)
            && minors.iter().all(|&(_, colour)| colour == minors[0].1)
    }
}

impl Default for ChessGame {
    fn default() -> Self {
        Self::new()
    }
}
