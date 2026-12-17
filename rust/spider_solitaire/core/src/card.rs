//! Card type and suit definitions for Spider Solitaire.

/// The four standard suits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

impl Suit {
    /// All suits in the order used for indexing (0‑3).
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

    /// Index of this suit (0‑3).
    #[inline]
    pub fn index(self) -> usize {
        match self {
            Suit::Spades => 0,
            Suit::Hearts => 1,
            Suit::Diamonds => 2,
            Suit::Clubs => 3,
        }
    }

    /// Plural suit name (used in SVG file names).
    #[inline]
    pub fn name(self) -> &'static str {
        match self {
            Suit::Spades => "Spades",
            Suit::Hearts => "Hearts",
            Suit::Diamonds => "Diamonds",
            Suit::Clubs => "Clubs",
        }
    }

    /// Single-letter suit code (S, H, D, C).
    #[inline]
    pub fn letter(self) -> char {
        match self {
            Suit::Spades => 'S',
            Suit::Hearts => 'H',
            Suit::Diamonds => 'D',
            Suit::Clubs => 'C',
        }
    }

    /// Is the suit red (Hearts or Diamonds)?
    #[inline]
    pub fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }
}

/// A playing card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    /// 1 = Ace, 13 = King.
    pub rank: u8,
    pub suit: Suit,
    /// `true` = face‑up, `false` = face‑down.
    pub face_up: bool,
}

impl Card {
    /// Create a new card.
    pub fn new(suit: Suit, rank: u8, face_up: bool) -> Card {
        Card {
            suit,
            rank,
            face_up,
        }
    }

    /// Is this card a King?
    #[inline]
    pub fn is_king(&self) -> bool {
        self.rank == 13
    }

    /// Is this card an Ace?
    #[inline]
    pub fn is_ace(&self) -> bool {
        self.rank == 1
    }

    /// Is this card red (Hearts or Diamonds)?
    #[inline]
    pub fn is_red(&self) -> bool {
        self.suit.is_red()
    }

    /// Rank label: `A`, `2`‑`10`, `J`, `Q`, or `K`.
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

    /// File name of this card's SVG, following the
    /// `{Rank}_of_{Suit}.svg` pattern (e.g. `Ace_of_Spades.svg`).
    pub fn svg_filename(&self) -> String {
        let rank_name = match self.rank {
            1 => "Ace".to_string(),
            11 => "Jack".to_string(),
            12 => "Queen".to_string(),
            13 => "King".to_string(),
            rank => rank.to_string(),
        };
        format!("{}_of_{}.svg", rank_name, self.suit.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_filenames_match_assets_naming() {
        let cards = [
            Card::new(Suit::Spades, 1, true),
            Card::new(Suit::Hearts, 10, true),
            Card::new(Suit::Diamonds, 13, true),
            Card::new(Suit::Clubs, 12, true),
        ];
        let expected = [
            "Ace_of_Spades.svg",
            "10_of_Hearts.svg",
            "King_of_Diamonds.svg",
            "Queen_of_Clubs.svg",
        ];
        for (c, e) in cards.iter().zip(expected) {
            assert_eq!(c.svg_filename(), e);
        }
    }
}
