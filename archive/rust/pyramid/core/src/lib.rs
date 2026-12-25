//! Pyramid Solitaire core game logic, independent of any display layer.
//!
//! This crate owns the full rules state for Pyramid as described in
//! the module docs of [`game`]: a 28-card pyramid (rows of 1–7 cards),
//! a 24-card stock turned one at a time to a waste pile, removal of
//! lone Kings and of exposed pairs summing to 13, optional waste
//! redeals, and win/loss detection. It has no rendering or windowing
//! dependencies, mirroring `klondike_core`. The ggez front-end lives
//! in the separate `pyramid_app` crate (`rust/pyramid/app/`); the
//! core API is exercised by the integration tests under `tests/`.
//!
//! Rules reference:
//! - Pagat — "Pyramid": https://www.pagat.com/solitaire/pyramid.html
//! - Wikipedia — "Pyramid (solitaire)":
//!   https://en.wikipedia.org/wiki/Pyramid_(solitaire)

pub mod card;
pub mod game;
pub mod shuffle;

pub use card::{Card, Suit};
pub use game::{Location, PYRAMID_CARDS, PYRAMID_ROWS, PyramidConfig, PyramidGame, PyramidMove};
pub use shuffle::new_deck;
