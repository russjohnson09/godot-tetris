//! Klondike game state, rules configuration, and legal-move handling.
//!
//! Pile conventions: in every pile vector the *last* element is the top
//! card. Stock is a stack whose top is drawn first; the waste is a stack
//! whose last element is the only playable card. Tableau piles keep any
//! face-down cards as a prefix and face-up cards as a suffix.
//!
//! Every successful mutating action first pushes a full snapshot onto
//! the undo history, so [`KlondikeGame::undo`] restores the exact prior
//! state (including passes and move count).

use crate::card::{Card, Suit};
use crate::shuffle::{new_deck, shuffle_deck};

pub const NUM_TABLEAU_PILES: usize = 7;
pub const NUM_FOUNDATIONS: usize = 4;
pub const CARDS_PER_FOUNDATION: usize = 13;
/// Cards in the stock after a standard deal (52 − 28 tableau cards).
pub(crate) const STOCK_DECK_CARDS: usize = 24;

/// Index of a tableau pile, `0..NUM_TABLEAU_PILES`.
pub type TableauIndex = usize;
/// Index of a foundation pile, `0..NUM_FOUNDATIONS` (see [`Suit::index`]).
pub type FoundationIndex = usize;

/// Where a move's cards come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Top card of the waste pile.
    Waste,
    /// Face-up run of tableau pile `pile` starting at card index `start`.
    Tableau { pile: TableauIndex, start: usize },
    /// Top card of foundation `0` (only movable when retreat is allowed).
    Foundation(FoundationIndex),
}

/// Rules configuration for a game. Defaults follow the modern casual
/// standard from the rules doc: draw 1, unlimited stock passes, and no
/// foundation retreat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameConfig {
    /// Cards turned from stock to waste at once: 1 or 3.
    pub draw_count: usize,
    /// Maximum number of redeals (waste turned back into stock).
    /// `None` means unlimited passes.
    pub pass_limit: Option<usize>,
    /// Whether foundation top cards may move back to the tableau.
    pub allow_foundation_retreat: bool,
}

impl Default for GameConfig {
    fn default() -> GameConfig {
        GameConfig {
            draw_count: 1,
            pass_limit: None,
            allow_foundation_retreat: false,
        }
    }
}

/// Full clone of the mutable game state, used for undo.
#[derive(Clone, Debug)]
struct Snapshot {
    stock: Vec<Card>,
    waste: Vec<Card>,
    foundations: [Vec<Card>; NUM_FOUNDATIONS],
    tableau: [Vec<Card>; NUM_TABLEAU_PILES],
    passes_used: usize,
    moves_made: usize,
}

#[derive(Clone, Debug)]
pub struct KlondikeGame {
    pub config: GameConfig,
    /// Face-down draw pile; the last element is drawn first.
    pub stock: Vec<Card>,
    /// Turned cards; only the last element is playable.
    pub waste: Vec<Card>,
    /// One pile per suit (see [`Suit::index`]), Ace at the bottom.
    pub foundations: [Vec<Card>; NUM_FOUNDATIONS],
    /// The seven tableau piles, bottom card first.
    pub tableau: [Vec<Card>; NUM_TABLEAU_PILES],
    /// Redeals performed so far in this game.
    pub passes_used: usize,
    /// Successful player actions taken (draws, redeals, and moves).
    pub moves_made: usize,
    /// Seed the deck was shuffled with, when the position came from
    /// [`new_game`](Self::new_game). `None` for positions built from
    /// an explicit deck or layout (tests, debug positions).
    pub seed: Option<u64>,
    /// The stock's original draw order (first-drawn card first),
    /// captured when the deal was made. The `solver` module needs it
    /// to rebuild the deck template the `lonelybot` engine requires;
    /// `None` for short decks and positions built without a deal.
    pub(crate) stock_template: Option<Box<[Card]>>,
    history: Vec<Snapshot>,
}

/// True when `cards` (bottom first) is a descending, alternating-color
/// run of face-up cards — the only shape movable as a tableau unit.
pub fn is_valid_sequence(cards: &[Card]) -> bool {
    if cards.is_empty() || !cards.iter().all(|card| card.face_up) {
        return false;
    }
    cards.windows(2).all(|pair| {
        let (lower, upper) = (pair[0], pair[1]);
        upper.rank + 1 == lower.rank && upper.is_red() != lower.is_red()
    })
}

/// Whether `card` may be placed on tableau pile `dest` (bottom first).
/// An empty pile accepts only a King.
pub fn can_place_on_tableau(card: Card, dest: &[Card]) -> bool {
    match dest.last() {
        None => card.is_king(),
        Some(top) => top.face_up && top.rank == card.rank + 1 && top.is_red() != card.is_red(),
    }
}

/// Whether `card` may be placed on foundation pile `dest` (bottom first):
/// an Ace starts an empty pile; afterwards ascending in one suit.
pub fn can_place_on_foundation(card: Card, dest: &[Card]) -> bool {
    match dest.first() {
        None => card.is_ace(),
        Some(bottom) => {
            card.suit == bottom.suit && dest.last().map(|top| top.rank + 1) == Some(card.rank)
        }
    }
}

impl KlondikeGame {
    /// A new shuffled game dealt from a fresh deck using `seed`.
    pub fn new_game(config: GameConfig, seed: u64) -> KlondikeGame {
        let mut deck = new_deck();
        shuffle_deck(&mut deck, seed);
        let mut game = KlondikeGame::new_from_deck(config, deck);
        game.seed = Some(seed);
        game
    }

    /// A new game dealt from an explicit deck (bottom of the deck vec
    /// first). Cards are dealt pile by pile and only each pile's top
    /// card is face-up, matching the standard Klondike deal.
    pub fn new_from_deck(config: GameConfig, deck: Vec<Card>) -> KlondikeGame {
        let (tableau, stock) = deal(deck);
        // The stock vec's last card is drawn first, so the draw order
        // the solver needs is the stock in reverse. Only a full 24-card
        // stock yields a usable template.
        let stock_template = (stock.len() == STOCK_DECK_CARDS).then(|| {
            stock
                .iter()
                .rev()
                .copied()
                .collect::<Vec<Card>>()
                .into_boxed_slice()
        });
        KlondikeGame {
            config,
            stock,
            waste: Vec::new(),
            foundations: Default::default(),
            tableau,
            passes_used: 0,
            moves_made: 0,
            seed: None,
            stock_template,
            history: Vec::new(),
        }
    }

    /// An empty layout with the given config: no cards anywhere. Useful
    /// for tests and for building custom positions.
    pub fn empty(config: GameConfig) -> KlondikeGame {
        KlondikeGame {
            config,
            stock: Vec::new(),
            waste: Vec::new(),
            foundations: Default::default(),
            tableau: Default::default(),
            passes_used: 0,
            moves_made: 0,
            seed: None,
            stock_template: None,
            history: Vec::new(),
        }
    }

    /// A debug position one move away from winning: 51 cards are on
    /// the foundations and the only card not yet up — the King of
    /// Spades, face-up on tableau pile 0 — completes the game with a
    /// single [`move_to_foundation`](Self::move_to_foundation) call.
    /// The stock, waste, and remaining tableau piles are empty, and
    /// the move/pass counters and undo history start cleared.
    ///
    /// Intended for exercising win handling (end screens, animations,
    /// sounds, autoplay finish) without playing a whole deal first.
    pub fn debug_one_move_from_win(config: GameConfig) -> KlondikeGame {
        let mut game = KlondikeGame::empty(config);
        for suit in Suit::ALL {
            let top_rank = if suit == Suit::Spades {
                CARDS_PER_FOUNDATION as u8 - 1
            } else {
                CARDS_PER_FOUNDATION as u8
            };
            game.foundations[suit.index()] = (1..=top_rank)
                .map(|rank| Card::new(suit, rank, true))
                .collect();
        }
        game.tableau[0] = vec![Card::new(Suit::Spades, CARDS_PER_FOUNDATION as u8, true)];
        game
    }

    /// Replaces this game's position with the
    /// [`debug_one_move_from_win`](Self::debug_one_move_from_win) layout,
    /// preserving the current [`GameConfig`](GameConfig) (draw count,
    /// pass limit, foundation-retreat setting). Counters and undo
    /// history are reset, as in a fresh game.
    pub fn set_debug_one_move_from_win(&mut self) {
        *self = KlondikeGame::debug_one_move_from_win(self.config);
    }

    /// A debug position one move away from the fully open endgame that
    /// [`can_auto_finish`](Self::can_auto_finish) gates: every card is
    /// face-up, the stock is empty, and the only waste card — the 5 of
    /// Hearts — still has to land on a tableau pile (it fits under the
    /// 6 of Spades topping pile 0, while its own foundation wants the
    /// 4 of Hearts first, so it cannot go straight up). After that one
    /// [`move_to_tableau`](Self::move_to_tableau) the stock and waste
    /// are empty with nothing left to reveal, and
    /// [`auto_to_foundations`](Self::auto_to_foundations) sweeps the
    /// interleaved hearts/spades runs to a win.
    ///
    /// Intended for exercising an "auto-finish" button without playing
    /// a whole deal first. The move/pass counters and undo history
    /// start cleared.
    pub fn debug_one_move_from_auto_finish(config: GameConfig) -> KlondikeGame {
        let mut game = KlondikeGame::empty(config);
        game.foundations[Suit::Spades.index()] = (1..=5)
            .map(|rank| Card::new(Suit::Spades, rank, true))
            .collect();
        game.foundations[Suit::Hearts.index()] = (1..=3)
            .map(|rank| Card::new(Suit::Hearts, rank, true))
            .collect();
        for suit in [Suit::Diamonds, Suit::Clubs] {
            game.foundations[suit.index()] = (1..=CARDS_PER_FOUNDATION as u8)
                .map(|rank| Card::new(suit, rank, true))
                .collect();
        }
        // Two interleaved face-up runs; their tops peel to the
        // foundations in alternation, so the auto-finish sweep never
        // stalls. The 5 of Hearts lands on pile 0's 6 of Spades.
        game.tableau[0] = vec![
            Card::new(Suit::Hearts, 13, true),
            Card::new(Suit::Spades, 12, true),
            Card::new(Suit::Hearts, 11, true),
            Card::new(Suit::Spades, 10, true),
            Card::new(Suit::Hearts, 9, true),
            Card::new(Suit::Spades, 8, true),
            Card::new(Suit::Hearts, 7, true),
            Card::new(Suit::Spades, 6, true),
        ];
        game.tableau[1] = vec![
            Card::new(Suit::Spades, 13, true),
            Card::new(Suit::Hearts, 12, true),
            Card::new(Suit::Spades, 11, true),
            Card::new(Suit::Hearts, 10, true),
            Card::new(Suit::Spades, 9, true),
            Card::new(Suit::Hearts, 8, true),
            Card::new(Suit::Spades, 7, true),
            Card::new(Suit::Hearts, 6, true),
        ];
        game.tableau[2] = vec![Card::new(Suit::Hearts, 4, true)];
        game.waste = vec![Card::new(Suit::Hearts, 5, true)];
        game
    }

    /// Replaces this game's position with the
    /// [`debug_one_move_from_auto_finish`](Self::debug_one_move_from_auto_finish)
    /// layout, preserving the current [`GameConfig`](GameConfig) (draw
    /// count, pass limit, foundation-retreat setting). Counters and
    /// undo history are reset, as in a fresh game.
    pub fn set_debug_one_move_from_auto_finish(&mut self) {
        *self = KlondikeGame::debug_one_move_from_auto_finish(self.config);
    }

    /// Foundation pile for `suit`.
    pub fn foundation_for(&self, suit: Suit) -> &Vec<Card> {
        &self.foundations[suit.index()]
    }

    pub fn foundation_count(&self) -> usize {
        self.foundations.iter().map(Vec::len).sum()
    }

    /// Face-down cards still hidden in the tableau piles.
    pub fn face_down_count(&self) -> usize {
        self.tableau
            .iter()
            .flat_map(|pile| pile.iter())
            .filter(|card| !card.face_up)
            .count()
    }

    pub fn is_won(&self) -> bool {
        self.foundation_count() == NUM_FOUNDATIONS * CARDS_PER_FOUNDATION
    }

    /// Lost when the foundations are incomplete and no legal action —
    /// including drawing or redealing the stock — remains.
    pub fn is_lost(&self) -> bool {
        !self.is_won() && !self.has_legal_moves()
    }

    /// Whether the waste may be turned over into a new stock right now.
    pub fn can_redeal(&self) -> bool {
        if self.waste.is_empty() {
            return false;
        }
        match self.config.pass_limit {
            Some(limit) => self.passes_used < limit,
            None => true,
        }
    }

    /// Turns cards from the stock to the waste, or redeals the waste as
    /// a new stock when the stock is empty. Returns false when neither
    /// is possible (empty stock and no redeal available).
    pub fn draw_from_stock(&mut self) -> bool {
        if self.stock.is_empty() {
            return self.redeal();
        }
        self.push_history();
        self.turn_packet();
        self.moves_made += 1;
        true
    }

    /// Redeal: the waste pile, flipped as a block face-down, becomes the
    /// new stock. Only valid when the stock is empty and passes remain.
    pub fn redeal(&mut self) -> bool {
        if !self.stock.is_empty() || !self.can_redeal() {
            return false;
        }
        self.push_history();
        self.stock = self
            .waste
            .iter()
            .rev()
            .map(|card| Card::new(card.suit, card.rank, false))
            .collect();
        self.waste.clear();
        self.passes_used += 1;
        self.moves_made += 1;
        true
    }

    /// Moves the cards of `source` onto tableau pile `dest` if legal.
    /// Relocating a whole tableau pile into an empty pile is legal
    /// (standard Klondike allows any King-headed run onto an empty
    /// column) even though it leaves the position unchanged; move
    /// search and autoplay skip it as non-productive. Returns whether
    /// the move happened.
    pub fn move_to_tableau(&mut self, source: Source, dest: TableauIndex) -> bool {
        if dest >= NUM_TABLEAU_PILES {
            return false;
        }
        let Some(cards) = self.moving_cards(source) else {
            return false;
        };
        if !can_place_on_tableau(cards[0], &self.tableau[dest]) {
            return false;
        }
        self.push_history();
        self.take_cards(source, cards.len());
        self.tableau[dest].extend(cards);
        self.moves_made += 1;
        true
    }

    /// Moves the single top card of `source` to its suit's foundation
    /// pile if legal. Foundation sources are never valid here.
    pub fn move_to_foundation(&mut self, source: Source) -> bool {
        let Some(cards) = self.moving_cards(source) else {
            return false;
        };
        if cards.len() != 1 {
            return false;
        }
        let card = cards[0];
        let pile = &self.foundations[card.suit.index()];
        if !can_place_on_foundation(card, pile) {
            return false;
        }
        self.push_history();
        self.take_cards(source, 1);
        self.foundations[card.suit.index()].push(card);
        self.moves_made += 1;
        true
    }

    /// Repeatedly moves any waste/tableau top card that legally fits a
    /// foundation, until none does. Returns how many cards moved.
    /// Each card is its own undoable step.
    pub fn auto_to_foundations(&mut self) -> usize {
        let mut moved = 0;
        while self.auto_step() {
            moved += 1;
        }
        moved
    }

    /// Whether the deal has reached the fully open endgame: the stock
    /// and waste are empty and no tableau card is face-down. With
    /// nothing left to draw or reveal, a front-end may offer to finish
    /// the round for the player via
    /// [`auto_to_foundations`](Self::auto_to_foundations).
    pub fn can_auto_finish(&self) -> bool {
        !self.is_won()
            && self.stock.is_empty()
            && self.waste.is_empty()
            && self.face_down_count() == 0
    }

    /// Clones the position (piles, config, counters) with an empty undo
    /// history. Search/AI code only needs the position to simulate
    /// moves; cloning the history would make every simulation copy one
    /// full snapshot per move made so far — cost that grows without
    /// bound in a long-running game and eventually makes each
    /// simulated move slower than the last.
    pub(crate) fn clone_without_history(&self) -> KlondikeGame {
        KlondikeGame {
            config: self.config,
            stock: self.stock.clone(),
            waste: self.waste.clone(),
            foundations: self.foundations.clone(),
            tableau: self.tableau.clone(),
            passes_used: self.passes_used,
            moves_made: self.moves_made,
            seed: self.seed,
            stock_template: self.stock_template.clone(),
            history: Vec::new(),
        }
    }

    /// Whether [`undo`](Self::undo) would currently succeed.
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Restores the state before the last successful action.
    pub fn undo(&mut self) -> bool {
        let Some(snapshot) = self.history.pop() else {
            return false;
        };
        self.stock = snapshot.stock;
        self.waste = snapshot.waste;
        self.foundations = snapshot.foundations;
        self.tableau = snapshot.tableau;
        self.passes_used = snapshot.passes_used;
        self.moves_made = snapshot.moves_made;
        true
    }

    /// Whether any legal action remains: a stock draw/redeal, a move to
    /// a foundation, a tableau-to-tableau move, or a foundation retreat.
    pub fn has_legal_moves(&self) -> bool {
        if self.is_won() {
            return false;
        }
        if !self.stock.is_empty() || self.can_redeal() {
            return true;
        }
        self.any_card_move()
    }

    fn any_card_move(&self) -> bool {
        if self.waste_top_move_exists() {
            return true;
        }
        if self.tableau_move_exists() {
            return true;
        }
        self.config.allow_foundation_retreat && self.foundation_move_exists()
    }

    fn waste_top_move_exists(&self) -> bool {
        let Some(&card) = self.waste.last() else {
            return false;
        };
        can_place_on_foundation(card, &self.foundations[card.suit.index()])
            || self
                .tableau
                .iter()
                .any(|pile| can_place_on_tableau(card, pile))
    }

    fn foundation_move_exists(&self) -> bool {
        self.foundations
            .iter()
            .flat_map(|pile| pile.last())
            .any(|&card| {
                self.tableau
                    .iter()
                    .any(|pile| can_place_on_tableau(card, pile))
            })
    }

    fn tableau_move_exists(&self) -> bool {
        for (src, pile) in self.tableau.iter().enumerate() {
            if self.tableau_pile_move_exists(src, pile) {
                return true;
            }
        }
        false
    }

    fn tableau_pile_move_exists(&self, src: TableauIndex, pile: &[Card]) -> bool {
        if let Some(&top) = pile.last() {
            let foundation = &self.foundations[top.suit.index()];
            if top.face_up && can_place_on_foundation(top, foundation) {
                return true;
            }
        }
        (0..pile.len()).any(|start| self.sequence_move_exists(src, pile, start))
    }

    fn sequence_move_exists(&self, src: TableauIndex, pile: &[Card], start: usize) -> bool {
        let run = &pile[start..];
        if run.is_empty() || !is_valid_sequence(run) {
            return false;
        }
        self.tableau
            .iter()
            .enumerate()
            // Whole-pile relocation into an empty pile is a legal move
            // (move_to_tableau allows it) but changes nothing, so it
            // must not count as a remaining action — otherwise a lone
            // King could shuffle between empty columns forever and the
            // game would never be lost.
            .filter(|&(dst, dest)| dst != src && !(start == 0 && dest.is_empty()))
            .any(|(_, dest)| can_place_on_tableau(run[0], dest))
    }

    /// The cards `source` would move, if they are movable at all:
    /// waste top, a valid face-up tableau run, or (with retreat enabled)
    /// a foundation top.
    fn moving_cards(&self, source: Source) -> Option<Vec<Card>> {
        match source {
            Source::Waste => self.waste.last().copied().map(|card| vec![card]),
            Source::Foundation(pile) => self.foundation_cards(pile),
            Source::Tableau { pile, start } => self.tableau_cards(pile, start),
        }
    }

    fn foundation_cards(&self, pile: FoundationIndex) -> Option<Vec<Card>> {
        if !self.config.allow_foundation_retreat {
            return None;
        }
        self.foundations
            .get(pile)?
            .last()
            .copied()
            .map(|card| vec![card])
    }

    fn tableau_cards(&self, pile: TableauIndex, start: usize) -> Option<Vec<Card>> {
        let pile_cards = self.tableau.get(pile)?;
        let run = pile_cards.get(start..)?;
        if run.is_empty() || !is_valid_sequence(run) {
            return None;
        }
        Some(run.to_vec())
    }

    /// Removes `count` cards from `source`, flipping a newly exposed
    /// face-down tableau card on the source pile.
    fn take_cards(&mut self, source: Source, count: usize) {
        match source {
            Source::Waste => {
                self.waste.truncate(self.waste.len() - count);
            }
            Source::Foundation(pile) => {
                self.foundations[pile].truncate(self.foundations[pile].len() - count);
            }
            Source::Tableau { pile, start } => {
                self.tableau[pile].truncate(start);
                self.flip_exposed(pile);
            }
        }
    }

    /// Flips the top card of a tableau pile if it is face-down.
    fn flip_exposed(&mut self, pile: TableauIndex) {
        if let Some(top) = self.tableau[pile].last_mut() {
            top.face_up = true;
        }
    }

    /// Turns up to `draw_count` stock cards onto the waste, face-up and
    /// in draw order (the last turned card ends up on top).
    fn turn_packet(&mut self) {
        let count = self.config.draw_count.min(self.stock.len());
        for _ in 0..count {
            if let Some(mut card) = self.stock.pop() {
                card.face_up = true;
                self.waste.push(card);
            }
        }
    }

    /// One auto-foundation step: waste first, then tableau tops in order.
    fn auto_step(&mut self) -> bool {
        if self.move_to_foundation(Source::Waste) {
            return true;
        }
        (0..NUM_TABLEAU_PILES).any(|pile| {
            self.tableau[pile].last().is_some_and(|card| card.face_up)
                && self.move_to_foundation(Source::Tableau {
                    pile,
                    start: self.tableau[pile].len() - 1,
                })
        })
    }

    fn push_history(&mut self) {
        self.history.push(Snapshot {
            stock: self.stock.clone(),
            waste: self.waste.clone(),
            foundations: self.foundations.clone(),
            tableau: self.tableau.clone(),
            passes_used: self.passes_used,
            moves_made: self.moves_made,
        });
    }
}

/// Deals `deck`: pile `i` receives `i + 1` cards with only the top
/// face-up; the remainder becomes the face-down stock.
fn deal(mut deck: Vec<Card>) -> ([Vec<Card>; NUM_TABLEAU_PILES], Vec<Card>) {
    let mut tableau: [Vec<Card>; NUM_TABLEAU_PILES] = Default::default();
    for (pile_idx, pile) in tableau.iter_mut().enumerate() {
        for _ in 0..=pile_idx {
            match deck.pop() {
                Some(card) => pile.push(card),
                None => break,
            }
        }
        if let Some(top) = pile.last_mut() {
            top.face_up = true;
        }
    }
    for card in &mut deck {
        card.face_up = false;
    }
    (tableau, deck)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_without_history_copies_the_position_but_not_undo() {
        let mut game = KlondikeGame::empty(GameConfig::default());
        game.tableau[0] = vec![Card::new(Suit::Hearts, 7, true)];
        game.tableau[1] = vec![Card::new(Suit::Spades, 8, true)];
        assert!(game.move_to_tableau(Source::Tableau { pile: 0, start: 0 }, 1,));

        let mut scratch = game.clone_without_history();
        assert_eq!(scratch.tableau, game.tableau);
        assert_eq!(scratch.moves_made, game.moves_made);
        assert!(!scratch.undo(), "scratch clones carry no undo history");
        assert!(game.undo(), "the original keeps its undo history");
    }
}
