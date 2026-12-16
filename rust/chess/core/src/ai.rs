//! Configurable negamax AI (material + checkmate scores).
//!
//! The search is deliberately modest — like the AIs in
//! `rust/checkers` and `rust/scrabble` it is a baseline opponent for
//! human play, AI-vs-AI demos and tests, not a chess engine. There is
//! no opening book or tablebase; evaluation is material only
//! (pawn 100, knight 320, bishop 330, rook 500, queen 900) with
//! checkmate scored as decisive.
//!
//! Strength is selected with [`Difficulty`]: Casual (the default)
//! searches two plies, Skilled three, Expert four and Master five
//! (alpha-beta pruning with capture-first move ordering keeps the
//! deeper levels usable), while Novice searches a single ply and
//! sometimes blunders with a uniformly random legal move. See
//! `docs/AI_LIBRARIES.MD` in this repository for the survey of
//! external Rust chess libraries (the `chess` and `shakmaty` rules
//! crates, the `stockfish` UCI wrapper, `chess-vector-engine`, and
//! `lazychess`) that were considered for this AI and why the
//! dependency-free search was kept.
//!
//! [`best_move`] is the historical entry point: it always plays the
//! best move at Casual depth with no randomness, so existing callers
//! and tests keep their exact behaviour. Front-ends that want a
//! strength setting should call [`best_move_with_difficulty`] (or
//! the seeded variant when they need reproducible randomness).
//! All entry points return `None` when the game is over or it is
//! not `player`'s turn.

use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{ChessGame, Color, GameStatus, Move};

const MATE_SCORE: i32 = 1_000_000;
/// Alpha-beta window bound, safely negatable in `i32`.
const INF: i32 = 1_000_000_000;

/// AI strength level: search depth (in plies, root move included)
/// plus, for Novice only, a probability of playing a random legal
/// move instead of the best one.
///
/// | Level   | Depth | Blunder rate |
/// |---------|-------|--------------|
/// | Novice  | 1     | 40%          |
/// | Casual  | 2     | 0% (default) |
/// | Skilled | 3     | 0%           |
/// | Expert  | 4     | 0%           |
/// | Master  | 5     | 0%           |
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Difficulty {
    Novice = 1,
    #[default]
    Casual = 2,
    Skilled = 3,
    Expert = 4,
    Master = 5,
}

impl Difficulty {
    /// Every level, weakest to strongest.
    pub const ALL: [Difficulty; 5] = [
        Difficulty::Novice,
        Difficulty::Casual,
        Difficulty::Skilled,
        Difficulty::Expert,
        Difficulty::Master,
    ];

    /// Numeric level `1..=5` (also accepted by [`Difficulty::parse`]).
    pub fn level(self) -> u32 {
        self as u32
    }

    /// Human-readable name, e.g. `"Casual"`.
    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Novice => "Novice",
            Difficulty::Casual => "Casual",
            Difficulty::Skilled => "Skilled",
            Difficulty::Expert => "Expert",
            Difficulty::Master => "Master",
        }
    }

    /// Plies searched including the root move.
    pub fn depth(self) -> u32 {
        self.level()
    }

    /// Probability (`0.0..=1.0`) of playing a uniformly random legal
    /// move instead of the searched best move. Only Novice blunders.
    pub fn blunder_rate(self) -> f64 {
        match self {
            Difficulty::Novice => 0.40,
            _ => 0.0,
        }
    }

    /// Next stronger level, wrapping Master back to Novice (the
    /// menu cycle key).
    pub fn next(self) -> Difficulty {
        match self {
            Difficulty::Novice => Difficulty::Casual,
            Difficulty::Casual => Difficulty::Skilled,
            Difficulty::Skilled => Difficulty::Expert,
            Difficulty::Expert => Difficulty::Master,
            Difficulty::Master => Difficulty::Novice,
        }
    }

    /// Next weaker level, wrapping Novice back to Master.
    pub fn prev(self) -> Difficulty {
        match self {
            Difficulty::Novice => Difficulty::Master,
            Difficulty::Casual => Difficulty::Novice,
            Difficulty::Skilled => Difficulty::Casual,
            Difficulty::Expert => Difficulty::Skilled,
            Difficulty::Master => Difficulty::Expert,
        }
    }

    /// Level from its number (`1..=5`), if in range.
    pub fn from_level(level: u32) -> Option<Difficulty> {
        Difficulty::ALL.into_iter().find(|d| d.level() == level)
    }

    /// Parse a level name or number, case-insensitively. Accepts
    /// `"1".."5"` and `novice`/`beginner`/`easy`, `casual`/`medium`/
    /// `normal`, `skilled`/`hard`, `expert`, and `master`/`strong`.
    /// Suitable for the `CHESS_DIFFICULTY` /
    /// `CHESS_AI_DIFFICULTY` environment variables.
    pub fn parse(text: &str) -> Option<Difficulty> {
        match text.trim().to_ascii_lowercase().as_str() {
            "1" | "novice" | "beginner" | "easy" => Some(Difficulty::Novice),
            "2" | "casual" | "medium" | "normal" | "default" => Some(Difficulty::Casual),
            "3" | "skilled" | "hard" => Some(Difficulty::Skilled),
            "4" | "expert" => Some(Difficulty::Expert),
            "5" | "master" | "strong" => Some(Difficulty::Master),
            _ => None,
        }
    }

    /// Difficulty from the `CHESS_DIFFICULTY` or
    /// `CHESS_AI_DIFFICULTY` environment variables, falling back to
    /// [`Difficulty::Casual`] when neither is set to a known value.
    pub fn from_env() -> Difficulty {
        for var in ["CHESS_DIFFICULTY", "CHESS_AI_DIFFICULTY"] {
            if let Ok(value) = std::env::var(var)
                && let Some(difficulty) = Difficulty::parse(&value)
            {
                return difficulty;
            }
        }
        Difficulty::default()
    }
}

impl std::fmt::Display for Difficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Difficulty {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Difficulty::parse(text).ok_or_else(|| format!("unknown chess difficulty: {text:?}"))
    }
}

/// Best move at the historical default strength: two-ply negamax,
/// no randomness. Equivalent to Casual via
/// [`best_move_with_difficulty`]; kept so existing callers and
/// tests keep their exact behaviour.
pub fn best_move(game: &ChessGame, player: Color) -> Option<Move> {
    best_move_with_depth(game, player, Difficulty::Casual.depth())
}

/// Best move at an explicit search depth in plies (root move
/// included; `0` is treated as `1`), with no randomness.
pub fn best_move_with_depth(game: &ChessGame, player: Color, depth: u32) -> Option<Move> {
    if game.is_game_over() || game.current_player != player {
        return None;
    }
    let depth = depth.max(1);
    let mut best: Option<(Move, i32)> = None;
    let mut alpha = -INF;
    for mv in ordered_moves(game) {
        let mut next = game.clone();
        next.make_move(mv).ok()?;
        let score = -search(&next, depth - 1, -INF, -alpha);
        if best.as_ref().is_none_or(|(_, s)| score > *s) {
            best = Some((mv, score));
        }
        alpha = alpha.max(score);
    }
    best.map(|(mv, _)| mv)
}

/// Best move at `difficulty`, seeding any Novice blunder from the
/// current time. Use [`best_move_with_difficulty_seeded`] when
/// reproducible randomness matters (tests, demos).
pub fn best_move_with_difficulty(
    game: &ChessGame,
    player: Color,
    difficulty: Difficulty,
) -> Option<Move> {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x853c_49e6_748f_ea9b);
    best_move_with_difficulty_seeded(game, player, difficulty, seed)
}

/// Best move at `difficulty` with an explicit RNG seed. The seed
/// only matters at Novice, where it decides whether (and to which
/// uniformly random legal move) the AI blunders; every other level
/// is deterministic and ignores it.
pub fn best_move_with_difficulty_seeded(
    game: &ChessGame,
    player: Color,
    difficulty: Difficulty,
    seed: u64,
) -> Option<Move> {
    if game.is_game_over() || game.current_player != player {
        return None;
    }
    let mut rng = seed ^ 0xd1b5_4a32_d192_ed03;
    if difficulty.blunder_rate() > 0.0 && rand_unit(&mut rng) < difficulty.blunder_rate() {
        let moves = game.legal_moves();
        return match moves.split_first() {
            None => None,
            Some((_, rest)) => {
                let index = (splitmix64(&mut rng) % (rest.len() as u64 + 1)) as usize;
                Some(moves[index])
            }
        };
    }
    best_move_with_depth(game, player, difficulty.depth())
}

/// SplitMix64 step: small, fast, seedable without dependencies.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn rand_unit(state: &mut u64) -> f64 {
    // Top 53 bits mapped to [0, 1), like a double's mantissa.
    (splitmix64(state) >> 11) as f64 / (1u64 << 53) as f64
}

/// Legal moves ordered captures-first (most valuable victim first,
/// promotions preferred) so alpha-beta prunes early.
fn ordered_moves(game: &ChessGame) -> Vec<Move> {
    let mut moves = game.legal_moves();
    // Descending order by capture score via Reverse key.
    moves.sort_by_key(|&mv| std::cmp::Reverse(capture_score(game, mv)));
    moves
}

fn capture_score(game: &ChessGame, mv: Move) -> i32 {
    let pawn = crate::PieceKind::Pawn;
    let en_passant = game.piece_at(mv.from.0, mv.from.1).is_some_and(|p| {
        p.kind == pawn
            && mv.from.0 != mv.to.0
            && game.en_passant_square() == Some(mv.to)
            && game.piece_at(mv.to.0, mv.to.1).is_none()
    });
    let victim = if en_passant {
        pawn.value()
    } else {
        game.piece_at(mv.to.0, mv.to.1)
            .map(|p| p.kind.value())
            .unwrap_or(0)
    };
    let promotion = mv.promotion.map_or(0, |k| k.value());
    victim * 10 - mv.promotion.unwrap_or(pawn).value() / 10 + promotion
}

/// Negamax value for the side to move with alpha-beta pruning;
/// `depth` plies remain to search below this position.
fn search(game: &ChessGame, depth: u32, mut alpha: i32, beta: i32) -> i32 {
    match game.status() {
        GameStatus::Checkmate(_) => return -MATE_SCORE,
        GameStatus::Stalemate | GameStatus::Draw(_) => return 0,
        GameStatus::Playing => {}
    }
    let mover = game.current_player;
    if depth == 0 {
        return game.material_balance(mover);
    }
    let mut best = i32::MIN;
    for mv in ordered_moves(game) {
        let mut next = game.clone();
        if next.make_move(mv).is_err() {
            continue;
        }
        let score = -search(&next, depth - 1, -beta, -alpha);
        best = best.max(score);
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }
    if best == i32::MIN {
        game.material_balance(mover)
    } else {
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ChessGame, Color, PieceKind};

    fn free_piece_position() -> ChessGame {
        // White pawn on d5 can capture a hanging black queen on e6.
        ChessGame::from_position(
            &[
                (4, 7, PieceKind::King, Color::White),
                (4, 0, PieceKind::King, Color::Black),
                (3, 3, PieceKind::Pawn, Color::White),
                (4, 2, PieceKind::Queen, Color::Black),
            ],
            Color::White,
        )
    }

    #[test]
    fn ai_takes_free_piece() {
        let game = free_piece_position();
        let mv = best_move(&game, Color::White).expect("a move exists");
        assert_eq!(mv.to, (4, 2));
        assert_eq!(mv.from, (3, 3));
    }

    #[test]
    fn ai_delivers_checkmate_in_one() {
        // Back-rank mate: rook on a-file to a8.
        let game = ChessGame::from_position(
            &[
                (6, 0, PieceKind::King, Color::Black),
                (5, 1, PieceKind::Pawn, Color::Black),
                (6, 1, PieceKind::Pawn, Color::Black),
                (7, 1, PieceKind::Pawn, Color::Black),
                (4, 7, PieceKind::King, Color::White),
                (0, 7, PieceKind::Rook, Color::White),
            ],
            Color::White,
        );
        let mv = best_move(&game, Color::White).expect("mate exists");
        assert_eq!(mv.to, (0, 0));
    }

    #[test]
    fn ai_returns_none_when_not_its_turn() {
        let game = ChessGame::new();
        assert!(best_move(&game, Color::Black).is_none());
        assert!(best_move(&game, Color::White).is_some());
    }

    #[test]
    fn difficulty_levels_and_parse() {
        assert_eq!(Difficulty::default(), Difficulty::Casual);
        assert_eq!(Difficulty::ALL.map(|d| d.level()), [1, 2, 3, 4, 5],);
        assert_eq!(Difficulty::ALL.map(|d| d.depth()), [1, 2, 3, 4, 5],);
        assert_eq!(Difficulty::Novice.blunder_rate(), 0.40);
        assert_eq!(Difficulty::Master.blunder_rate(), 0.0);
        for (text, want) in [
            ("1", Difficulty::Novice),
            ("novice", Difficulty::Novice),
            (" Easy ", Difficulty::Novice),
            ("2", Difficulty::Casual),
            ("CASUAL", Difficulty::Casual),
            ("medium", Difficulty::Casual),
            ("3", Difficulty::Skilled),
            ("hard", Difficulty::Skilled),
            ("expert", Difficulty::Expert),
            ("5", Difficulty::Master),
            ("strong", Difficulty::Master),
        ] {
            assert_eq!(Difficulty::parse(text), Some(want), "parse({text:?})");
            assert_eq!(text.trim().parse::<Difficulty>(), Ok(want));
        }
        assert_eq!(Difficulty::parse("grandmaster"), None);
        assert_eq!(Difficulty::parse(""), None);
        assert_eq!(Difficulty::from_level(0), None);
        assert_eq!(Difficulty::from_level(6), None);
        assert_eq!(Difficulty::Master.next(), Difficulty::Novice);
        assert_eq!(Difficulty::Novice.prev(), Difficulty::Master);
        assert_eq!(Difficulty::Casual.next().prev(), Difficulty::Casual);
        assert_eq!(Difficulty::Expert.to_string(), "Expert");
    }

    #[test]
    fn difficulty_default_matches_historical_best_move() {
        // Casual/no-blunder must reproduce `best_move` exactly so
        // existing callers keep their behaviour.
        let game = free_piece_position();
        assert_eq!(
            best_move_with_difficulty_seeded(&game, Color::White, Difficulty::Casual, 42),
            best_move(&game, Color::White),
        );
        assert_eq!(
            best_move_with_depth(&game, Color::White, 2),
            best_move(&game, Color::White),
        );
    }

    #[test]
    fn every_difficulty_finds_free_piece_and_mate() {
        // Skilled and above have no blunders; Novice blunders only
        // sometimes, so sweep seeds until the searched move shows
        // up (it must appear for at least one seed).
        let game = free_piece_position();
        for difficulty in [Difficulty::Skilled, Difficulty::Expert, Difficulty::Master] {
            let mv = best_move_with_difficulty_seeded(&game, Color::White, difficulty, 7)
                .expect("a move exists");
            assert_eq!(mv.to, (4, 2), "{difficulty} should capture the queen");
        }
        let novice_moves: Vec<Move> = (0..64)
            .filter_map(|seed| {
                best_move_with_difficulty_seeded(&game, Color::White, Difficulty::Novice, seed)
            })
            .collect();
        assert!(
            novice_moves.iter().any(|mv| mv.to == (4, 2)),
            "novice depth-1 search should sometimes take the free queen"
        );
        assert!(
            novice_moves.iter().any(|mv| mv.to != (4, 2)),
            "novice should sometimes blunder instead of taking the queen"
        );

        let mate = ChessGame::from_position(
            &[
                (6, 0, PieceKind::King, Color::Black),
                (5, 1, PieceKind::Pawn, Color::Black),
                (6, 1, PieceKind::Pawn, Color::Black),
                (7, 1, PieceKind::Pawn, Color::Black),
                (4, 7, PieceKind::King, Color::White),
                (0, 7, PieceKind::Rook, Color::White),
            ],
            Color::White,
        );
        for difficulty in Difficulty::ALL {
            // Depth 1 (Novice) also sees mate in one when it does
            // not blunder; sweep seeds for a deterministic hit.
            let mates = (0..64).any(|seed| {
                best_move_with_difficulty_seeded(&mate, Color::White, difficulty, seed)
                    .is_some_and(|mv| mv.to == (0, 0))
            });
            assert!(mates, "{difficulty} should find the mate in one");
            if difficulty.blunder_rate() == 0.0 {
                let mv = best_move_with_difficulty_seeded(&mate, Color::White, difficulty, 99)
                    .expect("mate exists");
                assert_eq!(mv.to, (0, 0), "{difficulty} move");
            }
        }
    }

    #[test]
    fn novice_moves_are_always_legal() {
        let game = ChessGame::new();
        let legal = game.legal_moves();
        for seed in 0..128 {
            let mv =
                best_move_with_difficulty_seeded(&game, Color::White, Difficulty::Novice, seed)
                    .expect("opening move exists");
            assert!(legal.contains(&mv), "seed {seed}: {mv:?} must be legal");
        }
    }

    #[test]
    fn difficulty_respects_turn_and_game_over() {
        let game = ChessGame::new();
        assert!(
            best_move_with_difficulty_seeded(&game, Color::Black, Difficulty::Master, 1).is_none()
        );
        assert!(
            best_move_with_difficulty_seeded(&game, Color::Black, Difficulty::Novice, 1).is_none()
        );
    }
}
