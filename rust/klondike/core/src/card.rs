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

    /// File name of this card's SVG in `godot/board_games_godot3/assets/cards/` in the
    /// board_games Godot project, following the
    /// `{Rank}_of_{Suit}.svg` pattern documented in
    /// `docs/ASSETS_USED.MD` (e.g. `Ace_of_Spades.svg`, `10_of_Hearts.svg`).
    /// Front-ends use it to load card art and the asset updater
    /// (`klondike_update_cards`) uses it to know which file each
    /// downloaded SVG belongs in.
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
    fn svg_filename_matches_assets_used_naming() {
        assert_eq!(
            Card::new(Suit::Spades, 1, true).svg_filename(),
            "Ace_of_Spades.svg"
        );
        assert_eq!(
            Card::new(Suit::Hearts, 10, true).svg_filename(),
            "10_of_Hearts.svg"
        );
        assert_eq!(
            Card::new(Suit::Diamonds, 13, true).svg_filename(),
            "King_of_Diamonds.svg"
        );
        assert_eq!(
            Card::new(Suit::Clubs, 12, true).svg_filename(),
            "Queen_of_Clubs.svg"
        );
        assert_eq!(
            Card::new(Suit::Clubs, 11, true).svg_filename(),
            "Jack_of_Clubs.svg"
        );
    }

    #[test]
    fn svg_filenames_are_unique_across_the_deck() {
        let names: Vec<String> = crate::shuffle::new_deck()
            .iter()
            .map(Card::svg_filename)
            .collect();
        assert_eq!(names.len(), 52);
        let mut sorted = names.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 52);
    }
}
