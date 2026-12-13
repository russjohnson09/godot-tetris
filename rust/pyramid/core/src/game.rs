//! Pyramid solitaire game state, rules, and legal-move handling.
//!
//! Pyramid has 28 cards in a triangular pyramid (rows of 1, 2, …, 7
//! cards, top row 0) and a 24-card stock.
//!
//! - A pyramid card is *exposed* (available) when neither of the two
//!   cards below it that overlap it — `(row + 1, col)` and
//!   `(row + 1, col + 1)` — is still present. Bottom-row cards are
//!   exposed whenever present. Only the waste top is exposed from the
//!   stock/waste.
//! - A King (13) may be removed on its own. Two exposed cards whose
//!   ranks sum to 13 (Ace = 1 … King = 13) may be removed as a pair;
//!   the two members may be a pyramid card and the waste top, or two
//!   exposed pyramid cards.
//! - Stock cards turn to the waste one at a time
//!   ([`PyramidGame::draw_from_stock`]). When the stock is empty the
//!   waste may be turned face-down as a new stock, up to
//!   `redeals_allowed` times (a rule variant; see [`PyramidConfig`]).
//! - The game is won when the pyramid is empty and lost when no legal
//!   removal or draw remains and the pyramid is not empty.
//!
//! Every successful mutating action first pushes a full snapshot onto
//! the undo history, so [`PyramidGame::undo`] restores the exact prior
//! state (mirroring `klondike_core`).

use crate::card::Card;
use crate::shuffle::{new_deck, shuffle_deck};

/// Number of pyramid rows (1 + 2 + … + 7 = 28 cards).
pub const PYRAMID_ROWS: usize = 7;
/// Total cards in the pyramid.
pub const PYRAMID_CARDS: usize = 28;
/// Ranks of a removable pair sum to this (King = 13 alone).
pub const TARGET_SUM: u8 = 13;

/// Rules configuration for a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyramidConfig {
    /// How many times the exhausted waste may be turned back into a
    /// stock. `0` is the strict single-pass game; some versions allow
    /// one redeal (`1`).
    pub redeals_allowed: usize,
}

impl Default for PyramidConfig {
    fn default() -> PyramidConfig {
        PyramidConfig {
            redeals_allowed: 0,
        }
    }
}

/// Where a card available for removal sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    /// Pyramid card at (`row`, `col`) with `col <= row`.
    Pyramid { row: usize, col: usize },
    /// Top card of the waste pile.
    Waste,
}

/// A removable action (stock draws are separate, see
/// [`PyramidGame::draw_from_stock`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PyramidMove {
    /// Remove a lone King at `loc`.
    RemoveKing(Location),
    /// Remove two exposed cards whose ranks sum to 13.
    RemovePair(Location, Location),
}

/// Full clone of the mutable game state, used for undo.
#[derive(Clone, Debug)]
struct Snapshot {
    pyramid: Vec<Vec<Option<Card>>>,
    stock: Vec<Card>,
    waste: Vec<Card>,
    redeals_used: usize,
    moves_made: usize,
}

/// Pyramid game state. In `stock`, the last element is drawn first;
/// in `waste`, the last element is the only playable card.
#[derive(Clone, Debug)]
pub struct PyramidGame {
    pub config: PyramidConfig,
    /// Seven rows, top first; row `r` holds `r + 1` slots.
    pub pyramid: Vec<Vec<Option<Card>>>,
    /// Face-down draw pile; the last element is drawn first.
    pub stock: Vec<Card>,
    /// Turned cards; only the last element is playable.
    pub waste: Vec<Card>,
    /// Redeals performed so far.
    pub redeals_used: usize,
    /// Successful player actions taken (draws, redeals, removals).
    pub moves_made: usize,
    history: Vec<Snapshot>,
}

/// True when `a` and `b` are two distinct locations whose cards (if
/// both present) sum to 13.
fn ranks_sum_to_target(a: Card, b: Card) -> bool {
    a.rank.saturating_add(b.rank) == TARGET_SUM
}

impl PyramidGame {
    /// A new shuffled game dealt from a fresh deck using `seed`.
    pub fn new_game(config: PyramidConfig, seed: u64) -> PyramidGame {
        let mut deck = new_deck();
        shuffle_deck(&mut deck, seed);
        PyramidGame::new_from_deck(config, deck)
    }

    /// A new game dealt from an explicit deck (bottom of the deck vec
    /// first; cards are dealt from the end of the vec). The top 28
    /// cards form the pyramid row by row; the remainder is the stock.
    pub fn new_from_deck(config: PyramidConfig, mut deck: Vec<Card>) -> PyramidGame {
        let mut pyramid = Vec::with_capacity(PYRAMID_ROWS);
        for row in 0..PYRAMID_ROWS {
            let mut slots = Vec::with_capacity(row + 1);
            for _ in 0..=row {
                slots.push(deck.pop());
            }
            pyramid.push(slots);
        }
        PyramidGame {
            config,
            pyramid,
            stock: deck,
            waste: Vec::new(),
            redeals_used: 0,
            moves_made: 0,
            history: Vec::new(),
        }
    }

    /// An empty layout with the given config: no cards anywhere.
    /// Useful for tests and for building custom positions.
    pub fn empty(config: PyramidConfig) -> PyramidGame {
        PyramidGame {
            config,
            pyramid: (0..PYRAMID_ROWS).map(|row| vec![None; row + 1]).collect(),
            stock: Vec::new(),
            waste: Vec::new(),
            redeals_used: 0,
            moves_made: 0,
            history: Vec::new(),
        }
    }

    /// The card at `loc`, if any. `Location::Waste` is the waste top.
    pub fn card_at(&self, loc: Location) -> Option<Card> {
        match loc {
            Location::Waste => self.waste.last().copied(),
            Location::Pyramid { row, col } => {
                self.pyramid.get(row).and_then(|r| r.get(col)).copied().flatten()
            }
        }
    }

    /// Whether `loc` holds a card that anything may remove: present
    /// and exposed (see the module docs), or the waste top.
    pub fn is_available(&self, loc: Location) -> bool {
        match loc {
            Location::Waste => !self.waste.is_empty(),
            Location::Pyramid { row, col } => {
                self.card_at(loc).is_some() && self.is_exposed(row, col)
            }
        }
    }

    /// A pyramid card is exposed when it is in the bottom row or both
    /// overlapping cards in the row below have been removed.
    pub fn is_exposed(&self, row: usize, col: usize) -> bool {
        if row + 1 >= PYRAMID_ROWS {
            return true;
        }
        let below = &self.pyramid[row + 1];
        let left = below.get(col).copied().flatten();
        let right = below.get(col + 1).copied().flatten();
        left.is_none() && right.is_none()
    }

    /// Whether `loc` currently holds a King that may be removed alone.
    pub fn can_remove_king(&self, loc: Location) -> bool {
        self.is_available(loc)
            && self.card_at(loc).is_some_and(|card| card.is_king())
    }

    /// Whether two exposed cards of `a` and `b` sum to 13. The two
    /// locations must differ, so a card can never pair with itself
    /// (notably a lone King pairs only via [`Self::remove_king`]).
    pub fn can_remove_pair(&self, a: Location, b: Location) -> bool {
        if a == b {
            return false;
        }
        match (self.card_at(a), self.card_at(b)) {
            (Some(ca), Some(cb)) => {
                self.is_available(a) && self.is_available(b) && ranks_sum_to_target(ca, cb)
            }
            _ => false,
        }
    }

    /// Removes a lone available King. Returns whether it happened.
    pub fn remove_king(&mut self, loc: Location) -> bool {
        if !self.can_remove_king(loc) {
            return false;
        }
        self.push_history();
        self.take(loc);
        self.moves_made += 1;
        true
    }

    /// Removes two exposed cards summing to 13. Returns whether it
    /// happened.
    pub fn remove_pair(&mut self, a: Location, b: Location) -> bool {
        if !self.can_remove_pair(a, b) {
            return false;
        }
        self.push_history();
        self.take(a);
        self.take(b);
        self.moves_made += 1;
        true
    }

    /// Turns the next stock card face-up onto the waste, or redeals
    /// the waste as a new stock when the stock is empty and redeals
    /// remain. Returns false when neither is possible.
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

    /// Redeal: the waste pile, as a block, becomes the new stock so
    /// the cards are drawn in their original order. Only valid when
    /// the stock is empty and redeals remain.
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

    /// Applies a [`PyramidMove`] through the normal rules API.
    pub fn apply_move(&mut self, mv: PyramidMove) -> bool {
        match mv {
            PyramidMove::RemoveKing(loc) => self.remove_king(loc),
            PyramidMove::RemovePair(a, b) => self.remove_pair(a, b),
        }
    }

    /// All currently removable moves (Kings alone and summing pairs).
    /// Stock draws are handled by [`Self::draw_from_stock`].
    pub fn legal_moves(&self) -> Vec<PyramidMove> {
        let mut moves = Vec::new();
        let mut available: Vec<Location> = Vec::new();
        for row in 0..PYRAMID_ROWS {
            for col in 0..=row {
                let loc = Location::Pyramid { row, col };
                if self.is_available(loc) {
                    if self.can_remove_king(loc) {
                        moves.push(PyramidMove::RemoveKing(loc));
                    }
                    available.push(loc);
                }
            }
        }
        if self.is_available(Location::Waste) {
            if self.can_remove_king(Location::Waste) {
                moves.push(PyramidMove::RemoveKing(Location::Waste));
            }
            available.push(Location::Waste);
        }
        for i in 0..available.len() {
            for j in (i + 1)..available.len() {
                let (a, b) = (available[i], available[j]);
                if self.can_remove_pair(a, b) {
                    moves.push(PyramidMove::RemovePair(a, b));
                }
            }
        }
        moves
    }

    /// Cards still in the pyramid.
    pub fn pyramid_count(&self) -> usize {
        self.pyramid
            .iter()
            .flat_map(|row| row.iter())
            .filter(|slot| slot.is_some())
            .count()
    }

    /// Won when the pyramid is empty (stock/waste may remain).
    pub fn is_won(&self) -> bool {
        self.pyramid_count() == 0
    }

    /// Lost when unwon, no removal is possible, and neither a draw
    /// nor a redeal remains.
    pub fn is_lost(&self) -> bool {
        !self.is_won()
            && self.legal_moves().is_empty()
            && self.stock.is_empty()
            && !self.can_redeal()
    }

    /// Whether any action remains: a removal, a stock draw, or a
    /// redeal.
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
        self.pyramid = snapshot.pyramid;
        self.stock = snapshot.stock;
        self.waste = snapshot.waste;
        self.redeals_used = snapshot.redeals_used;
        self.moves_made = snapshot.moves_made;
        true
    }

    fn take(&mut self, loc: Location) {
        match loc {
            Location::Waste => {
                self.waste.pop();
            }
            Location::Pyramid { row, col } => {
                if let Some(slot) = self
                    .pyramid
                    .get_mut(row)
                    .and_then(|r| r.get_mut(col))
                {
                    *slot = None;
                }
            }
        }
    }

    fn push_history(&mut self) {
        self.history.push(Snapshot {
            pyramid: self.pyramid.clone(),
            stock: self.stock.clone(),
            waste: self.waste.clone(),
            redeals_used: self.redeals_used,
            moves_made: self.moves_made,
        });
    }
}
