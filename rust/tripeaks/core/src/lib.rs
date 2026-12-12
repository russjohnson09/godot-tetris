//! TriPeaks Solitaire core game logic, independent of any display layer.
//!
//! This crate owns the full rules state for TriPeaks as described in
//! the module docs of [`game`]: eighteen face-down peak cards in
//! three overlapping peaks, ten face-up base cards, a 24-card stock
//! turned one at a time to a waste pile, one-rank moves onto the
//! waste (with Ace/King wrap-around), optional waste redeals, and
//! win/loss detection. It has no rendering or windowing
//! dependencies, mirroring `klondike_core`.
//!
//! Rules reference:
//! - Pagat — "Tri-Peaks": https://www.pagat.com/solitaire/tripeaks.html
//! - Wikipedia — "TriPeaks": https://en.wikipedia.org/wiki/TriPeaks
//!
//! The ggez front-end is not part of this crate yet; the core API is
//! exercised by the integration tests under `tests/`.

pub mod card;
pub mod game;
pub mod shuffle;

pub use card::{Card, Suit};
pub use game::{
    BASE_CARDS, Location, PEAK_CARDS, TABLEAU_CARDS, TriPeaksConfig, TriPeaksGame,
    ranks_are_adjacent,
};
pub use shuffle::new_deck;
