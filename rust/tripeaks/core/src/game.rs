//! TriPeaks solitaire game state, rules, and legal-move handling.
//!
//! Layout: eighteen face-down cards form three overlapping peaks
//! (six cards each: a top, two middle, and three lower cards), and
//! ten face-up cards form the base row in front of the peaks. The
//! remaining 24 cards form the stock, with one turned to start the
//! waste.
//!
//! - A base card is available whenever present. A peak card is
//!   available (and face-up) exactly when every card covering it has
//!   been removed: a peak top is covered by its two middle cards; a
//!   middle card by the two lower cards it overlaps; a lower card by
//!   the base cards it overlaps (see [`base_coverers`]).
//! - An available tableau card may move to the waste when its rank is
//!   exactly one higher or one lower than the waste top (Ace/King
//!   wrap configured by [`TriPeaksConfig::wrap_around`]).
//! - Stock cards turn to the waste one at a time. When the stock is
//!   empty the waste may be redealt up to `redeals_allowed` times.
//! - The game is won when every tableau card has been removed and
//!   lost when no move, draw, or redeal remains.
//!
//! Every successful mutating action first pushes a full snapshot onto
//! the undo history, so [`TriPeaksGame::undo`] restores the exact
//! prior state (mirroring `klondike_core`).

use crate::card::Card;
use crate::shuffle::{new_deck, shuffle_deck};

/// Face-down peak cards (3 peaks × 6).
pub const PEAK_CARDS: usize = 18;
/// Face-up base-row cards.
pub const BASE_CARDS: usize = 10;
/// Total tableau cards.
pub const TABLEAU_CARDS: usize = PEAK_CARDS + BASE_CARDS;

/// Rules configuration for a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriPeaksConfig {
    /// How many times the exhausted waste may be turned back into a
    /// stock. `0` is the strict single-pass game.
    pub redeals_allowed: usize,
    /// Whether Ace/King wrap-around counts as one rank away.
    pub wrap_around: bool,
}

impl Default for TriPeaksConfig {
    fn default() -> TriPeaksConfig {
        TriPeaksConfig {
            redeals_allowed: 0,
            wrap_around: true,
        }
    }
}

/// A tableau card that may be moved to the waste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    /// Peak (face-down) card by global index `0..PEAK_CARDS`:
    /// `peak * 6 + local`, local 0 = top, 1–2 = middle, 3–5 = lower.
    Peak(usize),
    /// Base-row card by index `0..BASE_CARDS`.
    Base(usize),
}

/// Base-row indices covering the lower card `peak * 6 + 3 + lc`
/// (`lc` 0–2 left-to-right) of peak `peak`. Adjacent base cards
/// overlap the seam between neighbouring peaks.
fn base_coverers(peak: usize, lc: usize) -> [usize; 2] {
    match (peak, lc) {
        (0, 0) => [0, 1],
        (0, 1) => [1, 2],
        (0, 2) => [2, 3],
        (1, 0) => [3, 4],
        (1, 1) => [4, 5],
        (1, 2) => [5, 6],
        (2, 0) => [6, 7],
        (2, 1) => [7, 8],
        (_, _) => [8, 9],
    }
}

/// Whether `rank` is one rank away from `waste_rank` (optionally
/// wrapping between Ace and King).
pub fn ranks_are_adjacent(rank: u8, waste_rank: u8, wrap_around: bool) -> bool {
    let diff = (i16::from(rank) - i16::from(waste_rank)).abs();
    diff == 1 || (wrap_around && diff == 12)
}

/// Full clone of the mutable game state, used for undo.
#[derive(Clone, Debug)]
struct Snapshot {
    peaks: [Option<Card>; PEAK_CARDS],
    base: [Option<Card>; BASE_CARDS],
    stock: Vec<Card>,
    waste: Vec<Card>,
    redeals_used: usize,
    moves_made: usize,
}

/// TriPeaks game state. In `stock`, the last element is drawn first;
/// in `waste`, the last element is the only playable card.
#[derive(Clone, Debug)]
pub struct TriPeaksGame {
    pub config: TriPeaksConfig,
    /// The 18 peak cards, initially face-down.
    pub peaks: [Option<Card>; PEAK_CARDS],
    /// The 10 face-up base cards.
    pub base: [Option<Card>; BASE_CARDS],
    /// Face-down draw pile; the last element is drawn first.
    pub stock: Vec<Card>,
    /// Turned cards; only the last element is playable.
    pub waste: Vec<Card>,
    pub redeals_used: usize,
    pub moves_made: usize,
    history: Vec<Snapshot>,
}

impl TriPeaksGame {
    /// A new shuffled game dealt from a fresh deck using `seed`.
    pub fn new_game(config: TriPeaksConfig, seed: u64) -> TriPeaksGame {
        let mut deck = new_deck();
        shuffle_deck(&mut deck, seed);
        TriPeaksGame::new_from_deck(config, deck)
    }

    /// A new game dealt from an explicit deck (bottom of the deck vec
    /// first; cards are dealt from the end of the vec): 18 peak
    /// cards, 10 base cards, then the stock, and one stock card is
    /// turned to start the waste.
    pub fn new_from_deck(config: TriPeaksConfig, mut deck: Vec<Card>) -> TriPeaksGame {
        let mut peaks: [Option<Card>; PEAK_CARDS] = [None; PEAK_CARDS];
        for slot in peaks.iter_mut() {
            *slot = deck.pop();
        }
        let mut base: [Option<Card>; BASE_CARDS] = [None; BASE_CARDS];
        for slot in base.iter_mut() {
            *slot = deck.pop();
        }
        let mut game = TriPeaksGame {
            config,
            peaks,
            base,
            stock: deck,
            waste: Vec::new(),
            redeals_used: 0,
            moves_made: 0,
            history: Vec::new(),
        };
        if let Some(card) = game.stock.pop() {
            game.waste.push(card);
        }
        game
    }

    /// An empty layout with the given config: no cards anywhere.
    pub fn empty(config: TriPeaksConfig) -> TriPeaksGame {
        TriPeaksGame {
            config,
            peaks: [None; PEAK_CARDS],
            base: [None; BASE_CARDS],
            stock: Vec::new(),
            waste: Vec::new(),
            redeals_used: 0,
            moves_made: 0,
            history: Vec::new(),
        }
    }

    /// The card at `loc`, if present (peak cards report their card
    /// whether or not they are revealed yet).
    pub fn card_at(&self, loc: Location) -> Option<Card> {
        match loc {
            Location::Peak(index) => self.peaks.get(index).copied().flatten(),
            Location::Base(index) => self.base.get(index).copied().flatten(),
        }
    }

    /// Whether peak card `index` (`peak * 6 + local`) is uncovered:
    /// every card covering it has been removed.
    pub fn is_peak_exposed(&self, index: usize) -> bool {
        let (peak, local) = (index / 6, index % 6);
        let present = |slot: Option<Card>| slot.is_some();
        match local {
            0 => {
                // Top: covered by both middle cards of its peak.
                !present(self.peaks[peak * 6 + 1]) && !present(self.peaks[peak * 6 + 2])
            }
            1 => {
                // Middle-left: covered by lower-left and lower-middle.
                !present(self.peaks[peak * 6 + 3]) && !present(self.peaks[peak * 6 + 4])
            }
            2 => {
                // Middle-right: covered by lower-middle and lower-right.
                !present(self.peaks[peak * 6 + 4]) && !present(self.peaks[peak * 6 + 5])
            }
            _ => {
                // Lower cards: covered by their two base overlaps.
                let [a, b] = base_coverers(peak, local - 3);
                !present(self.base[a]) && !present(self.base[b])
            }
        }
    }

    /// Whether `loc` holds a card that may be moved: present and
    /// (for peak cards) exposed.
    pub fn is_available(&self, loc: Location) -> bool {
        match loc {
            Location::Base(_) => self.card_at(loc).is_some(),
            Location::Peak(index) => {
                self.card_at(loc).is_some() && self.is_peak_exposed(index)
            }
        }
    }

    /// Waste top card, if any.
    pub fn waste_top(&self) -> Option<Card> {
        self.waste.last().copied()
    }

    /// Whether the card at `loc` may move to the waste now.
    pub fn can_move_to_waste(&self, loc: Location) -> bool {
        match (self.card_at(loc), self.waste_top()) {
            (Some(card), Some(top)) => {
                self.is_available(loc)
                    && ranks_are_adjacent(card.rank, top.rank, self.config.wrap_around)
            }
            _ => false,
        }
    }

    /// Moves the card at `loc` onto the waste if legal.
    pub fn move_to_waste(&mut self, loc: Location) -> bool {
        if !self.can_move_to_waste(loc) {
            return false;
        }
        self.push_history();
        let taken = match loc {
            Location::Peak(index) => self.peaks[index].take(),
            Location::Base(index) => self.base[index].take(),
        };
        if let Some(card) = taken {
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

    /// All tableau locations that may move to the waste right now.
    pub fn legal_moves(&self) -> Vec<Location> {
        let mut moves = Vec::new();
        for index in 0..PEAK_CARDS {
            let loc = Location::Peak(index);
            if self.can_move_to_waste(loc) {
                moves.push(loc);
            }
        }
        for index in 0..BASE_CARDS {
            let loc = Location::Base(index);
            if self.can_move_to_waste(loc) {
                moves.push(loc);
            }
        }
        moves
    }

    /// Tableau cards still present.
    pub fn remaining(&self) -> usize {
        self.peaks.iter().chain(self.base.iter()).filter(|s| s.is_some()).count()
    }

    /// Won when the tableau is empty.
    pub fn is_won(&self) -> bool {
        self.remaining() == 0
    }

    /// Lost when unwon, no move is possible, and neither a draw nor a
    /// redeal remains.
    pub fn is_lost(&self) -> bool {
        !self.is_won()
            && self.legal_moves().is_empty()
            && self.stock.is_empty()
            && !self.can_redeal()
    }

    /// Whether any action remains: a move, a draw, or a redeal.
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
        self.peaks = snapshot.peaks;
        self.base = snapshot.base;
        self.stock = snapshot.stock;
        self.waste = snapshot.waste;
        self.redeals_used = snapshot.redeals_used;
        self.moves_made = snapshot.moves_made;
        true
    }

    fn push_history(&mut self) {
        self.history.push(Snapshot {
            peaks: self.peaks,
            base: self.base,
            stock: self.stock.clone(),
            waste: self.waste.clone(),
            redeals_used: self.redeals_used,
            moves_made: self.moves_made,
        });
    }
}
