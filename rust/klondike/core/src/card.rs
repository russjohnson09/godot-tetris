//! A single playing card: suit, rank (1 = Ace … 13 = King), face state.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

    /// Index of this suit's foundation pile (0–3, in `Suit::ALL` order).
    pub fn index(self) -> usize {
        match self {
            Suit::Spades => 0,
            Suit::Hearts => 1,
            Suit::Diamonds => 2,
            Suit::Clubs => 3,
        }
    }

    pub fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }

    /// Single-letter suit code used in compact card labels (e.g. `AS`).
    pub fn letter(self) -> char {
        match self {
            Suit::Spades => 'S',
            Suit::Hearts => 'H',
            Suit::Diamonds => 'D',
            Suit::Clubs => 'C',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub suit: Suit,
    /// Rank 1 (Ace) through 13 (King).
    pub rank: u8,
    pub face_up: bool,
}

impl Card {
    pub fn new(suit: Suit, rank: u8, face_up: bool) -> Card {
        Card {
            suit,
            rank,
            face_up,
        }
    }

    pub fn is_red(&self) -> bool {
        self.suit.is_red()
    }

    pub fn is_king(&self) -> bool {
        self.rank == 13
    }

    pub fn is_ace(&self) -> bool {
        self.rank == 1
    }

    /// Rank label: `A`, `2`–`10`, `J`, `Q`, or `K`.
    pub fn rank_label(&self) -> String {
        match self.rank {
            1 => "A".to_string(),
            11 => "J".to_string(),
            12 => "Q".to_string(),
            13 => "K".to_string(),
            rank => rank.to_string(),
        }
    }

    /// Compact label such as `AS` (ace of spades) or `10H`.
    pub fn label(&self) -> String {
        format!("{}{}", self.rank_label(), self.suit.letter())
    }
}
