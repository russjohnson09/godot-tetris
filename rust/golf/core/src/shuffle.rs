//! Ordered deck construction and a small seeded shuffle.
//!
//! A hand-rolled SplitMix64 generator keeps the core crate free of
//! external dependencies while still giving reproducible, seedable
//! deals (mirrors `klondike_core::shuffle`).

use crate::card::{Card, Suit};

/// The 52 cards in suit/rank order.
pub fn new_deck() -> Vec<Card> {
    new_deck_with_max_rank(13)
}

/// Cards in suit/rank order with ranks from Ace (1) up to `max_rank`
/// inclusive. `new_deck_with_max_rank(10)` is the 40-card kid-friendly
/// deck with the face cards (Jack/Queen/King) removed.
pub fn new_deck_with_max_rank(max_rank: u8) -> Vec<Card> {
    let max_rank = max_rank.clamp(1, 13);
    let mut deck = Vec::with_capacity(4 * max_rank as usize);
    for suit in Suit::ALL {
        for rank in 1..=max_rank {
            deck.push(Card::new(suit, rank));
        }
    }
    deck
}

/// SplitMix64 pseudo-random generator. Not suitable for security.
pub struct SmallRng {
    state: u64,
}

impl SmallRng {
    pub fn new(seed: u64) -> SmallRng {
        SmallRng { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }
}

/// In-place Fisher–Yates shuffle driven by `seed`.
pub fn shuffle_deck(deck: &mut [Card], seed: u64) {
    let mut rng = SmallRng::new(seed);
    for i in (1..deck.len()).rev() {
        let j = rng.below(i as u64 + 1) as usize;
        deck.swap(i, j);
    }
}
