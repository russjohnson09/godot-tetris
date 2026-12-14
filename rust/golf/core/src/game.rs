//! Golf solitaire game state, rules, and legal-move handling.
//!
//! - Four tableau piles of seven cards each (28 cards), all face-up;
//!   only the top card (last element) of a pile may be moved.
//! - The remaining 24 cards form the stock. One stock card is turned
//!   face-up to start the waste, and the waste top is the only other
//!   playable card.
//! - A tableau top may move to the waste when its rank is exactly one
//!   higher or one lower than the waste top, with wrap-around: an Ace
//!   plays on a King and a King on an Ace.
//! - The stock may be drawn to the waste at any time (one card at a
//!   time). When the stock is empty the waste may be redealt up to
//!   `redeals_allowed` times (a variant; the strict game allows none).
//! - The game is won ("holed out") when all tableau piles are empty.
//!   The score is the number of cards left in the tableau (lower is
//!   better; 0 is a hole-out).
//!
//! Every successful mutating action first pushes a full snapshot onto
//! the undo history, so [`GolfGame::undo`] restores the exact prior
//! state (mirroring `klondike_core`).

use crate::card::Card;
use crate::shuffle::{new_deck_with_max_rank, shuffle_deck};

/// Number of tableau piles.
pub const NUM_PILES: usize = 4;
/// Cards dealt to each tableau pile.
pub const CARDS_PER_PILE: usize = 7;

/// Rules configuration for a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GolfConfig {
    /// How many times the exhausted waste may be turned back into a
    /// stock. `0` is the strict single-pass game.
    pub redeals_allowed: usize,
    /// Whether ranks wrap around (Ace on King / King on Ace). The
    /// standard game allows wrap-around.
    pub wrap_around: bool,
    /// Highest dealt rank: `13` (King) for the standard 52-card deck,
    /// `10` for the kid-friendly deck with the face cards
    /// (Jack/Queen/King) removed. Values are clamped to `2..=13`
    /// when a game is dealt.
    pub max_rank: u8,
}

impl Default for GolfConfig {
    fn default() -> GolfConfig {
        GolfConfig {
            redeals_allowed: 0,
            wrap_around: true,
            max_rank: 13,
        }
    }
}

impl GolfConfig {
    /// The kid-friendly variant: no face cards (Ace through Ten only,
    /// a 40-card deck), Ace wraps around on Ten, and one waste redeal
    /// is allowed so a stuck kid can keep playing.
    pub fn kid_friendly() -> GolfConfig {
        GolfConfig {
            redeals_allowed: 1,
            wrap_around: true,
            max_rank: 10,
        }
    }

    /// The highest dealt rank after clamping into `2..=13`.
    pub fn effective_max_rank(&self) -> u8 {
        self.max_rank.clamp(2, 13)
    }
}

/// Full clone of the mutable game state, used for undo.
#[derive(Clone, Debug)]
struct Snapshot {
    tableau: [Vec<Card>; NUM_PILES],
    stock: Vec<Card>,
    waste: Vec<Card>,
    redeals_used: usize,
    moves_made: usize,
}

/// Golf game state. In every pile vector the last element is the top
/// card; the stock's last element is drawn first, and only the waste
/// top is playable.
#[derive(Clone, Debug)]
pub struct GolfGame {
    pub config: GolfConfig,
    /// The four tableau piles, bottom card first.
    pub tableau: [Vec<Card>; NUM_PILES],
    /// Face-down draw pile; the last element is drawn first.
    pub stock: Vec<Card>,
    /// Turned cards; only the last element is playable.
    pub waste: Vec<Card>,
    pub redeals_used: usize,
    pub moves_made: usize,
    history: Vec<Snapshot>,
}

/// Whether `rank` may be played on `waste_rank` (one higher/lower,
/// optionally wrapping between Ace and King) in a standard deck
/// (ranks up to King).
pub fn ranks_are_adjacent(rank: u8, waste_rank: u8, wrap_around: bool) -> bool {
    ranks_are_adjacent_within(rank, waste_rank, wrap_around, 13)
}

/// Like [`ranks_are_adjacent`], but the wrap-around pair is Ace and
/// `max_rank` — so with the kid-friendly deck (`max_rank` 10) an Ace
/// plays on a Ten.
pub fn ranks_are_adjacent_within(
    rank: u8,
    waste_rank: u8,
    wrap_around: bool,
    max_rank: u8,
) -> bool {
    let diff = (i16::from(rank) - i16::from(waste_rank)).abs();
    diff == 1 || (wrap_around && diff == i16::from(max_rank) - 1)
}

impl GolfGame {
    /// A new shuffled game dealt from a fresh deck using `seed`. The
    /// deck has no ranks above `config.max_rank`, so the kid-friendly
    /// config deals a 40-card deck with no face cards.
    pub fn new_game(config: GolfConfig, seed: u64) -> GolfGame {
        let mut deck = new_deck_with_max_rank(config.effective_max_rank());
        shuffle_deck(&mut deck, seed);
        GolfGame::new_from_deck(config, deck)
    }

    /// A new game dealt from an explicit deck (bottom of the deck vec
    /// first; cards are dealt from the end of the vec). Seven cards
    /// go to each pile in turn, the remainder is the stock, and the
    /// first stock card is turned to the waste.
    pub fn new_from_deck(config: GolfConfig, mut deck: Vec<Card>) -> GolfGame {
        let mut tableau: [Vec<Card>; NUM_PILES] = Default::default();
        for pile in tableau.iter_mut() {
            for _ in 0..CARDS_PER_PILE {
                if let Some(card) = deck.pop() {
                    pile.push(card);
                }
            }
        }
        let mut game = GolfGame {
            config,
            tableau,
            stock: deck,
            waste: Vec::new(),
            redeals_used: 0,
            moves_made: 0,
            history: Vec::new(),
        };
        // Start the waste with one face-up stock card, as in play.
        if let Some(card) = game.stock.pop() {
            game.waste.push(card);
        }
        game
    }

    /// An empty layout with the given config: no cards anywhere.
    pub fn empty(config: GolfConfig) -> GolfGame {
        GolfGame {
            config,
            tableau: Default::default(),
            stock: Vec::new(),
            waste: Vec::new(),
            redeals_used: 0,
            moves_made: 0,
            history: Vec::new(),
        }
    }

    /// Top card of tableau pile `pile`, if any.
    pub fn tableau_top(&self, pile: usize) -> Option<Card> {
        self.tableau.get(pile).and_then(|p| p.last()).copied()
    }

    /// Waste top card, if any.
    pub fn waste_top(&self) -> Option<Card> {
        self.waste.last().copied()
    }

    /// Whether pile `pile`'s top card may move to the waste now.
    pub fn can_move_to_waste(&self, pile: usize) -> bool {
        match (self.tableau_top(pile), self.waste_top()) {
            (Some(card), Some(top)) => ranks_are_adjacent_within(
                card.rank,
                top.rank,
                self.config.wrap_around,
                self.config.effective_max_rank(),
            ),
            _ => false,
        }
    }

    /// Moves pile `pile`'s top card onto the waste if legal.
    pub fn move_to_waste(&mut self, pile: usize) -> bool {
        if !self.can_move_to_waste(pile) {
            return false;
        }
        self.push_history();
        if let Some(card) = self.tableau[pile].pop() {
            self.waste.push(card);
        }
        self.moves_made += 1;
        true
    }

    /// Turns the next stock card onto the waste, or redeals the waste
    /// as a new stock when the stock is empty and redeals remain.
    pub fn draw_from_stock(&mut self) -> bool {
        if self.stock.is_empty() {
            return self.redeal();
        }
        self.push_history();
        if let Some(card) = self.stock.pop() {
            self.waste.push(card);
        }
        self.moves_made += 1;
        true
    }

    /// Redeal: the waste pile, as a block, becomes the new stock.
    pub fn redeal(&mut self) -> bool {
        if !self.stock.is_empty() || !self.can_redeal() {
            return false;
        }
        self.push_history();
        self.stock = self.waste.iter().rev().copied().collect();
        self.waste.clear();
        self.redeals_used += 1;
        self.moves_made += 1;
        true
    }

    /// Whether the waste may be turned over into a new stock now.
    pub fn can_redeal(&self) -> bool {
        !self.waste.is_empty() && self.redeals_used < self.config.redeals_allowed
    }

    /// Piles whose top card may move to the waste right now.
    pub fn legal_moves(&self) -> Vec<usize> {
        (0..NUM_PILES)
            .filter(|&pile| self.can_move_to_waste(pile))
            .collect()
    }

    /// Cards left in the tableau (the Golf score; lower is better).
    pub fn score(&self) -> usize {
        self.tableau.iter().map(Vec::len).sum()
    }

    /// Won ("holed out") when the tableau is empty.
    pub fn is_won(&self) -> bool {
        self.score() == 0
    }

    /// Lost when unwon, no pile can move, and neither a draw nor a
    /// redeal remains.
    pub fn is_lost(&self) -> bool {
        !self.is_won()
            && self.legal_moves().is_empty()
            && self.stock.is_empty()
            && !self.can_redeal()
    }

    /// Whether any action remains: a pile move, a draw, or a redeal.
    pub fn has_legal_moves(&self) -> bool {
        !self.is_won()
            && (!self.legal_moves().is_empty()
                || !self.stock.is_empty()
                || self.can_redeal())
    }

    /// Restores the state before the last successful action.
    pub fn undo(&mut self) -> bool {
        let Some(snapshot) = self.history.pop() else {
            return false;
        };
        self.tableau = snapshot.tableau;
        self.stock = snapshot.stock;
        self.waste = snapshot.waste;
        self.redeals_used = snapshot.redeals_used;
        self.moves_made = snapshot.moves_made;
        true
    }

    fn push_history(&mut self) {
        self.history.push(Snapshot {
            tableau: self.tableau.clone(),
            stock: self.stock.clone(),
            waste: self.waste.clone(),
            redeals_used: self.redeals_used,
            moves_made: self.moves_made,
        });
    }
}
