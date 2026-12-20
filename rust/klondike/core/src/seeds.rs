//! Seed scouting: rate deals by how easily the greedy autoplay AI
//! finishes them, so tools and front-ends can pick "easy" seeds.
//!
//! This is a heuristic, not a solver: [`rate_seed`] plays each deal
//! with the same [`Autoplay`](crate::ai::Autoplay) used for autoplay
//! mode and scores it by move count. Deals the greedy player cannot
//! win score worst regardless of how close it got — pair the score
//! with [`is_winnable`](crate::ai::is_winnable) if a true
//! winnability check is needed for a shortlisted seed.

use crate::ai::{AutoplayReport, autoplay};
use crate::game::{GameConfig, KlondikeGame};

/// How a single dealt game scored for easiness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeedRating {
    /// The seed that produced the deal.
    pub seed: u64,
    /// Whether the greedy autoplay won the deal.
    pub won: bool,
    /// Moves the autoplay applied. On a win this is the score;
    /// on a loss it is how far the AI got before stopping.
    pub moves: usize,
    /// Whether play stopped at the step budget rather than reaching
    /// a win or a dead end.
    pub hit_step_limit: bool,
    /// Face-down tableau cards in the initial deal — a rough static
    /// difficulty signal useful for ranking losses.
    pub face_down_at_deal: usize,
    /// Sort key: autoplay move count for wins, `usize::MAX` for
    /// losses. Lower is easier.
    pub score: usize,
}

/// Deals `seed` under `config` and plays it out with the greedy
/// [`autoplay`](crate::ai::autoplay) AI, returning a [`SeedRating`].
/// `max_steps` bounds the simulated game length (same semantics as
/// [`Autoplay::play`](crate::ai::Autoplay::play)).
pub fn rate_seed(config: GameConfig, seed: u64, max_steps: usize) -> SeedRating {
    let mut game = KlondikeGame::new_game(config, seed);
    let face_down_at_deal = game.face_down_count();
    let report: AutoplayReport = autoplay(&mut game, max_steps);
    SeedRating {
        seed,
        won: report.won,
        moves: report.moves,
        hit_step_limit: report.hit_step_limit,
        face_down_at_deal,
        score: if report.won { report.moves } else { usize::MAX },
    }
}
