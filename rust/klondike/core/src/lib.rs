//! Klondike Solitaire core game logic, independent of any display layer.
//!
//! This crate owns the full rules state described in
//! `docs/KLONDIKE_SOLITAIRE_RULES.MD`: seven tableau piles, four foundation
//! piles, the stock/waste pair, draw-1/draw-3 dealing, stock passes,
//! optional foundation retreat, move validation, undo history, and
//! win/loss detection. It has no rendering or windowing dependencies so
//! the same logic can be driven by the ggez app in `../app`, another
//! front-end, or tests.
//!
//! Rules summary (see the docs file for variations and scoring):
//! - Foundations build Ace → King in suit, one pile per suit.
//! - Tableau piles build downward in alternating colors; any valid
//!   face-up descending alternating-color sequence may move as a unit.
//! - Only a King-headed sequence may enter an empty tableau pile.
//! - A face-down tableau card flips only when exposed as the pile top.
//! - Stock cards turn to the waste `draw_count` at a time (1 or 3);
//!   only the waste top is playable. Turning the waste into a new stock
//!   is a redeal, bounded by `pass_limit` when one is configured.
//!
//! The [`ai`] module adds a simple greedy [`Autoplay`] player that can
//! drive any game to completion (or a dead end) using only this API.
//!
//! The [`solver`] module adds an exact solver (via the `lonelybot`
//! engine) that returns a complete winning line for deals it can
//! represent — much stronger than the greedy player, but slower and
//! limited to standard full-deck positions.
//!
//! The [`fun_facts`] module holds short, seeded solitaire fun facts
//! ([`FUN_FACTS`] / [`random_fun_fact`]) for front-ends to show at
//! startup.
//!
//! For exercising win handling without playing a full deal,
//! [`KlondikeGame::debug_one_move_from_win`] builds (and
//! [`KlondikeGame::set_debug_one_move_from_win`] installs) a position
//! that is exactly one foundation move from winning, while
//! [`KlondikeGame::debug_one_move_from_auto_finish`] builds a fully
//! revealed endgame one waste-to-tableau move away from the point
//! where [`KlondikeGame::can_auto_finish`] offers to finish the deal.

pub mod ai;
pub mod card;
pub mod fun_facts;
pub mod game;
pub mod seeds;
pub mod shuffle;
pub mod solver;

pub use ai::{Autoplay, AutoplayMove, AutoplayReport, apply_move, autoplay, is_winnable};
pub use seeds::{SeedRating, rate_seed};
pub use solver::{
    DEFAULT_SOLVE_BUDGET, SolveLine, SolveStatus, solve_line, solve_line_with_budget,
};

pub use card::{Card, Suit};
pub use fun_facts::{FUN_FACTS, random_fun_fact};
pub use game::{
    FoundationIndex, GameConfig, KlondikeGame, Source, TableauIndex, can_place_on_foundation,
    can_place_on_tableau, is_valid_sequence,
};
pub use shuffle::new_deck;
