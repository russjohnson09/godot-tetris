/// Ordered deck construction and a small seeded shuffle.
use crate::card::{Card, Suit};

/// Returns a fresh, unshuffled deck of 52 cards.
pub fn new_deck() -> Vec<Card> {
    let mut deck = Vec::with_capacity(52);
    for suit in Suit::ALL {
        for rank in 1..=13 {
            deck.push(Card::new(suit, rank, false));
        }
    }
    deck
}

/// Simple deterministic pseudo‑random generator (SplitMix64). Not cryptographically
/// secure, but sufficient for reproducible solitaire deals.
pub struct SmallRng {
    state: u64,
}

impl SmallRng {
    pub fn new(seed: u64) -> Self {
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

/// In‑place Fisher‑Yates shuffle using a seeded RNG.
pub fn shuffle_deck(deck: &mut [Card], seed: u64) {
    let mut rng = SmallRng::new(seed);
    for i in (1..deck.len()).rev() {
        let j = rng.below(i as u64 + 1) as usize;
        deck.swap(i, j);
    }
}
