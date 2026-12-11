//! Mancala (Kalah variant) core game logic, independent of any display layer.
//!
//! This crate owns the full rules state for the standard Western
//! Kalah(6,4) game: six pits and one store per player, four seeds per
//! pit at the start (48 seeds total), counterclockwise sowing that
//! skips the opponent's store, a free turn when the last seed lands in
//! the player's own store, capturing across from an empty own pit, and
//! the endgame sweep when one side runs out of seeds. It has no
//! rendering or windowing dependencies so the same logic can be driven
//! by the ggez app in `../app`, another front-end, or tests. Front-ends
//! that animate sowing drive moves stepwise (`begin_move` +
//! `sow_next_seed` + `finish_move`, dropping one seed at a time);
//! `make_move` is the same move resolved atomically.
//!
//! Rules summary:
//! - South moves first. A move picks up every seed from one of the
//!   mover's own non-empty pits and sows them one per pit
//!   counterclockwise, skipping the opponent's store (the mover's own
//!   store counts as a normal pit while sowing).
//! - If the last seed lands in the mover's own store, the mover takes
//!   another turn.
//! - If the last seed lands in an empty pit on the mover's own side,
//!   the mover captures that seed plus every seed in the opposite pit
//!   into their own store (and empties both pits). This fires even
//!   when the opposite pit is empty, capturing just the last seed.
//! - When either side's six pits are all empty the game ends at once:
//!   the other player sweeps every seed left on their side into their
//!   store. Most seeds in the store wins; equal stores is a draw.
//!
//! Background: <https://en.wikipedia.org/wiki/Mancala> (Kalah is the
//! North American variant described there).
//!
//! The [`ai`] module adds a simple greedy one-ply player
//! ([`best_move`]) that can drive a game using only this API.

pub mod ai;
pub mod game;

pub use ai::best_move;
pub use game::{
    GameState, MancalaGame, MoveError, MoveOutcome, NORTH_STORE, PIT_COUNT, PITS_PER_SIDE, Player,
    SEEDS_PER_PIT, SOUTH_STORE, TOTAL_SEEDS,
};
