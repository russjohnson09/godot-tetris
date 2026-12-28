//! A single playing card: suit and rank (1 = Ace … 13 = King).

/// One of the four suits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

    /// Index in [`Suit::ALL`].
    pub fn index(self) -> usize {
        match self {
            Suit::Spades => 0,
            Suit::Hearts => 1,
            Suit::Diamonds => 2,
            Suit::Clubs => 3,
        }
    }

    /// Plural suit name used in card SVG file names (e.g. `Spades`).
    pub fn name(self) -> &'static str {
        match self {
            Suit::Spades => "Spades",
            Suit::Hearts => "Hearts",
            Suit::Diamonds => "Diamonds",
            Suit::Clubs => "Clubs",
        }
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

/// A single playing card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub suit: Suit,
    /// Rank 1 (Ace) through 13 (King).
    pub rank: u8,
}

impl Card {
    pub fn new(suit: Suit, rank: u8) -> Card {
        Card { suit, rank }
    }

    pub fn is_king(&self) -> bool {
        self.rank == 13
    }

    /// Whether this is a face card (Jack, Queen, or King). The
    /// kid-friendly Golf variant deals a deck with no face cards.
    pub fn is_face_card(&self) -> bool {
        self.rank >= 11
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

    /// File name of this card's SVG in the shared card assets under `godot/board_games_godot3/assets/cards/`
    /// in the board_games Godot project, following the `{Rank}_of_{Suit}.svg` pattern documented in
    /// `rust/klondike/docs/ASSETS_USED.MD` (e.g. `Ace_of_Spades.svg`,
    /// `10_of_Hearts.svg`). Golf shares the same card SVG set as
    /// Klondike and Pyramid.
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
    fn svg_filename_matches_klondike_naming() {
        assert_eq!(
            Card::new(Suit::Spades, 1).svg_filename(),
            "Ace_of_Spades.svg"
        );
        assert_eq!(
            Card::new(Suit::Hearts, 10).svg_filename(),
            "10_of_Hearts.svg"
        );
        assert_eq!(
            Card::new(Suit::Diamonds, 13).svg_filename(),
            "King_of_Diamonds.svg"
        );
        assert_eq!(
            Card::new(Suit::Clubs, 12).svg_filename(),
            "Queen_of_Clubs.svg"
        );
        assert_eq!(
            Card::new(Suit::Clubs, 11).svg_filename(),
            "Jack_of_Clubs.svg"
        );
    }

    #[test]
    fn svg_filenames_are_unique_across_the_deck() {
        let mut names: Vec<String> = Vec::new();
        for &suit in &Suit::ALL {
            for rank in 1..=13u8 {
                names.push(Card::new(suit, rank).svg_filename());
            }
        }
        assert_eq!(names.len(), 52);
        let mut sorted = names.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 52);
    }
}
