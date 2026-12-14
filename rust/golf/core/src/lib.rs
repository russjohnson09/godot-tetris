//! Golf Solitaire core game logic, independent of any display layer.
//!
//! This crate owns the full rules state for Golf as described in the
//! module docs of [`game`]: four face-up tableau piles of seven cards,
//! a stock turned one at a time to a waste pile, one-rank moves onto
//! the waste (with Ace/King wrap-around), optional waste redeals,
//! score = cards left in the tableau, and win/loss detection. It has
//! no rendering or windowing dependencies, mirroring `klondike_core`.
//! The ggez front-end lives in the separate `golf_app` crate
//! (`rust/golf/app/`); the core API is exercised by the integration
//! tests under `tests/`.
//!
//! A kid-friendly variant is available through
//! [`GolfConfig::kid_friendly`]: the deck has no face cards (Ace
//! through Ten, 40 cards), Ace wraps around on Ten, and one waste
//! redeal is allowed. Its spoken-instruction front-end lives in
//! `rust/golf_kids/`.
//!
//! Rules reference:
//! - Pagat — "Golf": https://www.pagat.com/solitaire/golf.html
//! - Wikipedia — "Golf (card game)":
//!   https://en.wikipedia.org/wiki/Golf_(card_game)

pub mod card;
pub mod game;
pub mod shuffle;

pub use card::{Card, Suit};
pub use game::{
    CARDS_PER_PILE, GolfConfig, GolfGame, NUM_PILES, ranks_are_adjacent,
    ranks_are_adjacent_within,
};
pub use shuffle::{new_deck, new_deck_with_max_rank};
