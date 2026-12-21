/// Spider Solitaire core game logic, independent of any display layer.
use crate::card::Card;
use crate::shuffle::{new_deck, shuffle_deck};

/// Number of tableau columns (standard Spider uses 10).
pub const NUM_TABLEAU: usize = 10;
/// Number of cards in a complete suit sequence (King down to Ace).
pub const SEQ_LEN: usize = 13;

/// Suit grouping used to judge whether cards belong to the same suit
/// for sequence validity and automatic removal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SuitGrouping {
    /// Each of the four suits is distinct (classic Spider).
    #[default]
    Four,
    /// Red and black only (two‑suit variant).
    Two,
    /// All cards are treated as one suit.
    One,
}

impl SuitGrouping {
    /// Group key for a card under this grouping.
    #[inline]
    pub fn group_key(self, card: Card) -> u8 {
        match self {
            SuitGrouping::Four => card.suit as u8,
            SuitGrouping::Two => {
                if card.is_red() {
                    0
                } else {
                    1
                }
            }
            SuitGrouping::One => 0,
        }
    }
}

/// Rules configuration for a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SpiderConfig {
    /// Suit grouping (see [`SuitGrouping`]).
    pub suit_grouping: SuitGrouping,
}

/// Full clone of the mutable game state, used for undo.
#[derive(Clone, Debug)]
struct Snapshot {
    stock: Vec<Card>,
    tableau: [Vec<Card>; NUM_TABLEAU],
    moves_made: usize,
    passes_used: usize,
}

/// A move that can be applied to a [`SpiderGame`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpiderMove {
    /// Deal one card from the stock to each tableau column.
    DealStock,
    /// Move the valid run `start..` of source column `src` to
    /// destination column `dest`.
    MoveRun {
        src: usize,
        start: usize,
        dest: usize,
    },
}

/// Main game state.
pub struct SpiderGame {
    pub config: SpiderConfig,
    pub stock: Vec<Card>,
    pub tableau: [Vec<Card>; NUM_TABLEAU],
    pub moves_made: usize,
    pub passes_used: usize,
    pub seed: Option<u64>,
    history: Vec<Snapshot>,
}

impl SpiderGame {
    /// A new shuffled game using a fresh (double) deck and the given
    /// configuration. A complete game needs two decks (104 cards):
    /// 54 cards go to the tableau and 50 to the stock.
    pub fn new_game(config: SpiderConfig, seed: u64) -> SpiderGame {
        let mut deck = new_deck();
        deck.extend(new_deck());
        shuffle_deck(&mut deck, seed);
        let mut game = SpiderGame::new_from_deck(config, deck);
        game.seed = Some(seed);
        game
    }

    /// A new game dealt from an explicit deck (cards are dealt from
    /// the end of the vector, so the vector's last element is dealt
    /// first). The deal follows the standard Spider rules:
    /// - Columns 0‑3 receive 6 cards each; columns 4‑9 receive 5 cards each.
    /// - The remaining cards become the stock (face-down).
    pub fn new_from_deck(config: SpiderConfig, deck: Vec<Card>) -> SpiderGame {
        let (tableau, stock) = deal(deck);
        SpiderGame {
            config,
            stock,
            tableau,
            moves_made: 0,
            passes_used: 0,
            seed: None,
            history: Vec::new(),
        }
    }

    /// An empty layout with the given configuration.
    pub fn empty(config: SpiderConfig) -> SpiderGame {
        SpiderGame {
            config,
            stock: Vec::new(),
            tableau: Default::default(),
            moves_made: 0,
            passes_used: 0,
            seed: None,
            history: Vec::new(),
        }
    }

    /// The number of cards still on the tableau (including face-down).
    pub fn tableau_card_count(&self) -> usize {
        self.tableau.iter().map(|c| c.len()).sum()
    }

    /// The number of face-up cards on the tableau.
    pub fn face_up_count(&self) -> usize {
        self.tableau
            .iter()
            .map(|c| c.iter().filter(|card| card.face_up).count())
            .sum()
    }

    /// The number of cards still in play (tableau + stock).
    pub fn cards_in_play(&self) -> usize {
        self.tableau_card_count() + self.stock.len()
    }

    /// Whether all cards have been removed.
    pub fn is_won(&self) -> bool {
        self.tableau_card_count() == 0 && self.stock.is_empty()
    }

    /// Whether the game is lost: not won and no legal moves remain.
    pub fn is_lost(&self) -> bool {
        !self.is_won() && !self.has_legal_moves()
    }

    /// Whether any legal action remains.
    pub fn has_legal_moves(&self) -> bool {
        if self.is_won() {
            return false;
        }
        if !self.legal_moves().is_empty() {
            return true;
        }
        false
    }

    /// Whether the suffix `start..` of column `src` is a valid movable
    /// run: all cards face-up, same suit grouping, and strictly
    /// descending consecutive ranks.
    pub fn is_valid_run(&self, src: usize, start: usize) -> bool {
        if src >= NUM_TABLEAU {
            return false;
        }
        let pile = &self.tableau[src];
        if start >= pile.len() {
            return false;
        }
        let run = &pile[start..];
        if run.is_empty() {
            return false;
        }
        if !run.iter().all(|c| c.face_up) {
            return false;
        }
        let key = self.config.suit_grouping.group_key(run[0]);
        if run
            .iter()
            .any(|c| self.config.suit_grouping.group_key(*c) != key)
        {
            return false;
        }
        for i in 0..run.len() - 1 {
            if run[i + 1].rank != run[i].rank.saturating_sub(1) {
                return false;
            }
        }
        true
    }

    /// Whether the valid run `start..` of source column `src` can be
    /// moved to destination column `dest`: the destination must be
    /// empty, or its top card must be one rank higher than the run's
    /// bottom card.
    pub fn can_place(&self, src: usize, start: usize, dest: usize) -> bool {
        if src >= NUM_TABLEAU || dest >= NUM_TABLEAU || dest == src {
            return false;
        }
        if start >= self.tableau[src].len() {
            return false;
        }
        match self.tableau[dest].last() {
            None => true,
            Some(top) => {
                let bottom_rank = self.tableau[src][start].rank;
                top.rank == bottom_rank.saturating_add(1)
            }
        }
    }

    /// Whether a stock deal is currently legal: the stock has at least
    /// `NUM_TABLEAU` cards and no tableau column is empty.
    pub fn can_deal_stock(&self) -> bool {
        if self.stock.len() < NUM_TABLEAU {
            return false;
        }
        self.tableau.iter().all(|c| !c.is_empty())
    }

    /// Apply a move (stock deal or tableau run move) if legal.
    /// The underlying [`Self::deal_stock`] and [`Self::move_run`]
    /// validate the move and record it in the undo history.
    pub fn apply_move(&mut self, mv: SpiderMove) -> bool {
        match mv {
            SpiderMove::DealStock => self.deal_stock(),
            SpiderMove::MoveRun { src, start, dest } => self.move_run(src, start, dest),
        }
    }

    /// Deal one card from the stock to each tableau column (legal only
    /// when [`Self::can_deal_stock`] holds). Each dealt card is
    /// face-up.
    pub fn deal_stock(&mut self) -> bool {
        if !self.can_deal_stock() {
            return false;
        }
        // Record the state before the deal so the move is undoable
        // (apply_move and the app both funnel through here).
        self.push_history();
        for col in 0..NUM_TABLEAU {
            let Some(card) = self.stock.pop() else {
                break;
            };
            self.tableau[col].push(card);
            // Cards dealt from stock go face-up.
            if let Some(top) = self.tableau[col].last_mut() {
                top.face_up = true;
            }
        }
        // One applied move; a stock deal also consumes one pass.
        self.moves_made += 1;
        self.passes_used += 1;
        true
    }

    /// Move the valid run `start..` of source column `src` to
    /// destination column `dest`.
    pub fn move_run(&mut self, src: usize, start: usize, dest: usize) -> bool {
        if !self.is_valid_run(src, start) || !self.can_place(src, start, dest) {
            return false;
        }
        // Record the state before the move so it is undoable.
        self.push_history();
        // Take the run cards out of the source.
        let run: Vec<Card> = self.tableau[src][start..].to_vec();
        self.tableau[src].truncate(start);
        // Flip any newly exposed face-down card at the top of the source.
        self.flip_exposed(src);
        // Add the run to the destination.
        self.tableau[dest].extend(run);
        // Auto-remove any completed suit sequences.
        self.process_completions();
        self.moves_made += 1;
        true
    }

    /// List all legal moves.
    pub fn legal_moves(&self) -> Vec<SpiderMove> {
        let mut moves = Vec::new();
        // Stock deal, if legal.
        if self.can_deal_stock() {
            moves.push(SpiderMove::DealStock);
        }
        // Tableau run moves.
        for src in 0..NUM_TABLEAU {
            for start in 0..self.tableau[src].len() {
                if !self.is_valid_run(src, start) {
                    continue;
                }
                for dest in 0..NUM_TABLEAU {
                    if dest == src {
                        continue;
                    }
                    if self.can_place(src, start, dest) {
                        moves.push(SpiderMove::MoveRun { src, start, dest });
                    }
                }
            }
        }
        moves
    }

    /// Flip the top card of a tableau column if it is face-down.
    fn flip_exposed(&mut self, pile: usize) {
        if let Some(top) = self.tableau[pile].last_mut()
            && !top.face_up
        {
            top.face_up = true;
        }
    }

    /// Remove any completed suit sequences from the tableau.
    ///
    /// A column may hold several complete sequences stacked on top
    /// of each other; each one is removed until the top of the
    /// column is no longer a complete sequence.
    fn process_completions(&mut self) {
        for col in 0..NUM_TABLEAU {
            loop {
                let len = self.tableau[col].len();
                if len < SEQ_LEN {
                    break;
                }
                let start = len - SEQ_LEN;
                if !(self.is_valid_run(col, start) && self.tableau[col][start].rank == 13) {
                    break;
                }
                // Remove the completed sequence (King down to Ace).
                self.tableau[col].truncate(start);
                self.flip_exposed(col);
            }
        }
    }

    /// Push a snapshot of the current state onto the undo history.
    fn push_history(&mut self) {
        self.history.push(Snapshot {
            stock: self.stock.clone(),
            tableau: self.tableau.clone(),
            moves_made: self.moves_made,
            passes_used: self.passes_used,
        });
    }

    /// Undo the last move (stock deal or tableau move).
    pub fn undo(&mut self) -> bool {
        if let Some(snapshot) = self.history.pop() {
            self.stock = snapshot.stock;
            self.tableau = snapshot.tableau;
            self.moves_made = snapshot.moves_made;
            self.passes_used = snapshot.passes_used;
            return true;
        }
        false
    }
}

/// Create a new one‑suit Spider game using a single 52‑card deck.
/// The suit grouping is automatically set to [`SuitGrouping::One`].
/// This is the “Spider One Suit” variant.
pub fn new_one_suit_game(seed: u64) -> SpiderGame {
    let mut deck = new_deck(); // single 52‑card deck
    shuffle_deck(&mut deck, seed);
    let mut game = SpiderGame::new_from_deck(
        SpiderConfig {
            suit_grouping: SuitGrouping::One,
        },
        deck,
    );
    game.seed = Some(seed);
    game
}

/// Deal the initial Spider tableau and stock from a full deck.
/// - Columns 0‑3 receive 6 cards each; columns 4‑9 receive 5 cards each.
/// - The top card of each column is face-up; the rest are face-down.
/// - The remaining cards become the stock (face-down).
fn deal(mut deck: Vec<Card>) -> ([Vec<Card>; NUM_TABLEAU], Vec<Card>) {
    let mut tableau: [Vec<Card>; NUM_TABLEAU] = Default::default();
    for (col, pile) in tableau.iter_mut().enumerate() {
        let count = if col < 4 { 6 } else { 5 };
        for _ in 0..count {
            let Some(card) = deck.pop() else {
                break;
            };
            pile.push(card);
        }
        if let Some(top) = pile.last_mut() {
            top.face_up = true;
        }
    }
    (tableau, deck)
}
