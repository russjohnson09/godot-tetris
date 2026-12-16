//! A single canasta card: a suit + rank, or a joker. Canasta is played
//! with two shuffled decks plus the jokers, so identical cards appear
//! twice in a game.
//!
//! Rank order in the enum is ascending value order (Three low … Joker
//! high); `Ord` is only used for sorting convenience, not gameplay.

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

    /// Plural suit name used in card SVG file names (e.g. `Spades`),
    /// matching the shared asset set under `rust/klondike/assets/cards/`.
    pub fn name(self) -> &'static str {
        match self {
            Suit::Spades => "Spades",
            Suit::Hearts => "Hearts",
            Suit::Diamonds => "Diamonds",
            Suit::Clubs => "Clubs",
        }
    }

    /// Single-letter suit code used in compact labels (e.g. `AS`).
    pub fn letter(self) -> char {
        match self {
            Suit::Spades => 'S',
            Suit::Hearts => 'H',
            Suit::Diamonds => 'D',
            Suit::Clubs => 'C',
        }
    }

    pub fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }
}

/// Card rank. `Two` and `Joker` are the wild cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rank {
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
    Two,
    Joker,
}

impl Rank {
    /// Short label: `3`–`10`, `J`, `Q`, `K`, `A`, `2`, `JOKER`.
    pub fn label(self) -> &'static str {
        match self {
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
            Rank::Two => "2",
            Rank::Joker => "JOKER",
        }
    }

    /// Name used in the shared SVG file names (`{Rank}_of_{Suit}.svg`).
    fn svg_name(self) -> &'static str {
        match self {
            Rank::Jack => "Jack",
            Rank::Queen => "Queen",
            Rank::King => "King",
            Rank::Ace => "Ace",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Two => "2",
            Rank::Joker => "Joker",
        }
    }

    /// Meld/scoring value in points (red threes are scored separately
    /// and never melded; in a hand at the end they count -300).
    pub fn points(self) -> i32 {
        match self {
            Rank::Joker => 50,
            Rank::Two | Rank::Ace => 20,
            Rank::Eight
            | Rank::Nine
            | Rank::Ten
            | Rank::Jack
            | Rank::Queen
            | Rank::King => 10,
            Rank::Four | Rank::Five | Rank::Six | Rank::Seven | Rank::Three => 5,
        }
    }

    /// Whether this rank can head a meld (4 through Ace). Threes never
    /// meld in this implementation; 2s and jokers are wild.
    pub fn is_meldable(self) -> bool {
        matches!(
            self,
            Rank::Four
                | Rank::Five
                | Rank::Six
                | Rank::Seven
                | Rank::Eight
                | Rank::Nine
                | Rank::Ten
                | Rank::Jack
                | Rank::Queen
                | Rank::King
                | Rank::Ace
        )
    }

    pub fn is_wild(self) -> bool {
        matches!(self, Rank::Two | Rank::Joker)
    }
}

/// A single card. Jokers have no suit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub suit: Option<Suit>,
    pub rank: Rank,
}

impl Card {
    pub fn new(suit: Suit, rank: Rank) -> Card {
        Card {
            suit: Some(suit),
            rank,
        }
    }

    pub fn joker() -> Card {
        Card {
            suit: None,
            rank: Rank::Joker,
        }
    }

    pub fn is_joker(&self) -> bool {
        self.rank == Rank::Joker
    }

    pub fn is_wild(&self) -> bool {
        self.rank.is_wild()
    }

    /// A red three (3 of hearts/diamonds): laid down automatically.
    pub fn is_red_three(&self) -> bool {
        self.rank == Rank::Three && self.suit.is_some_and(|s| s.is_red())
    }

    /// A black three (3 of spades/clubs): discard-only in this
    /// implementation.
    pub fn is_black_three(&self) -> bool {
        self.rank == Rank::Three && self.suit.is_some_and(|s| !s.is_red())
    }

    pub fn points(&self) -> i32 {
        self.rank.points()
    }

    /// Compact label such as `AS`, `10H`, `2C`, or `JOKER`.
    pub fn label(&self) -> String {
        match self.suit {
            Some(suit) => format!("{}{}", self.rank.label(), suit.letter()),
            None => "JOKER".to_string(),
        }
    }

    /// File name of this card's SVG in the shared card assets
    /// (`{Rank}_of_{Suit}.svg`, e.g. `Ace_of_Spades.svg`) — the same
    /// set Klondike, Golf and Pyramid use. Jokers have no asset and
    /// fall back to a drawn face.
    pub fn svg_filename(&self) -> Option<String> {
        self.suit
            .map(|suit| format!("{}_of_{}.svg", self.rank.svg_name(), suit.name()))
    }
}

/// Build a fresh, shuffled 108-card canasta deck: two standard decks
/// plus two jokers each (four jokers total).
pub fn new_deck(rng: &mut dyn FnMut() -> u64) -> Vec<Card> {
    let mut deck = Vec::with_capacity(108);
    for _ in 0..2 {
        for &suit in &Suit::ALL {
            for rank in [
                Rank::Ace,
                Rank::Two,
                Rank::Three,
                Rank::Four,
                Rank::Five,
                Rank::Six,
                Rank::Seven,
                Rank::Eight,
                Rank::Nine,
                Rank::Ten,
                Rank::Jack,
                Rank::Queen,
                Rank::King,
            ] {
                deck.push(Card::new(suit, rank));
            }
        }
        deck.push(Card::joker());
        deck.push(Card::joker());
    }
    shuffle(&mut deck, rng);
    deck
}

/// Fisher–Yates shuffle driven by the caller's RNG (keeps the core
/// dependency-free and deterministic under test seeds).
pub fn shuffle(deck: &mut [Card], rng: &mut dyn FnMut() -> u64) {
    for i in (1..deck.len()).rev() {
        let j = (rng() % (i as u64 + 1)) as usize;
        deck.swap(i, j);
    }
}

/// Sort key for displaying a hand: ranks high→low (A K Q J 10…4),
/// then black threes, then 2s, then jokers. Suits break ties.
pub fn hand_sort_key(card: &Card) -> (u8, u8) {
    let rank_key = match card.rank {
        Rank::Ace => 13,
        Rank::King => 12,
        Rank::Queen => 11,
        Rank::Jack => 10,
        Rank::Ten => 9,
        Rank::Nine => 8,
        Rank::Eight => 7,
        Rank::Seven => 6,
        Rank::Six => 5,
        Rank::Five => 4,
        Rank::Four => 3,
        Rank::Three => 2,
        Rank::Two => 1,
        Rank::Joker => 0,
    };
    let suit_key = card.suit.map_or(0, |s| s.letter() as u8);
    (rank_key, suit_key)
}

/// Sort a hand for display.
pub fn sort_hand(hand: &mut [Card]) {
    // Descending order by sort key via Reverse key.
    hand.sort_by_key(|&c| std::cmp::Reverse(hand_sort_key(&c)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut() -> u64 {
        let mut state = seed;
        move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state >> 11
        }
    }

    #[test]
    fn deck_has_108_cards_with_expected_composition() {
        let mut rng = lcg(42);
        let deck = new_deck(&mut rng);
        assert_eq!(deck.len(), 108);
        assert_eq!(deck.iter().filter(|c| c.is_joker()).count(), 4);
        assert_eq!(deck.iter().filter(|c| c.is_red_three()).count(), 4);
        assert_eq!(deck.iter().filter(|c| c.is_black_three()).count(), 4);
        // Two of every suited card.
        for &suit in &Suit::ALL {
            assert_eq!(
                deck.iter()
                    .filter(|c| c.suit == Some(suit) && c.rank == Rank::Ace)
                    .count(),
                2
            );
        }
    }

    #[test]
    fn card_points_match_canasta_values() {
        assert_eq!(Card::joker().points(), 50);
        assert_eq!(Card::new(Suit::Spades, Rank::Two).points(), 20);
        assert_eq!(Card::new(Suit::Spades, Rank::Ace).points(), 20);
        assert_eq!(Card::new(Suit::Spades, Rank::King).points(), 10);
        assert_eq!(Card::new(Suit::Spades, Rank::Eight).points(), 10);
        assert_eq!(Card::new(Suit::Spades, Rank::Seven).points(), 5);
        assert_eq!(Card::new(Suit::Spades, Rank::Three).points(), 5);
    }

    #[test]
    fn labels_and_svg_names() {
        let ace = Card::new(Suit::Spades, Rank::Ace);
        assert_eq!(ace.label(), "AS");
        assert_eq!(
            ace.svg_filename().as_deref(),
            Some("Ace_of_Spades.svg")
        );
        assert_eq!(Card::joker().label(), "JOKER");
        assert_eq!(Card::joker().svg_filename(), None);
        assert!(Card::new(Suit::Hearts, Rank::Three).is_red_three());
        assert!(Card::new(Suit::Clubs, Rank::Three).is_black_three());
    }
}
