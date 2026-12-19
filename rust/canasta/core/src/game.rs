//! Canasta game state and rules (simplified classic canasta).
//!
//! Four seats in two partnerships: seats 0+2 against 1+3. Seat 0 is
//! the human player in the GUI; the core treats all seats alike and
//! the `ai` module drives the others.
//!
//! Turn flow per player: draw phase (take 2 from the stock or the
//! whole discard pile), then meld phase (lay any number of melds),
//! then discard one card to end the turn. The pile freezes when a
//! wild card (2/joker) is discarded, and may then only be taken with
//! a natural pair matching its top card. See `rust/canasta/README.MD`
//! for the full rule list and the deliberate simplifications from the
//! classic game.

use crate::card::{Card, Rank, new_deck, sort_hand};

/// Number of seats at the table.
pub const NUM_PLAYERS: usize = 4;
/// Number of partnerships.
pub const NUM_TEAMS: usize = 2;
/// Cards dealt to each player.
pub const HAND_SIZE: usize = 11;
/// First team to reach this many points wins the match.
pub const MATCH_TARGET_SCORE: i32 = 5000;
/// Bonus for a canasta melded without wild cards.
pub const CLEAN_CANASTA_BONUS: i32 = 500;
/// Bonus for a canasta melded with at least one wild card.
pub const DIRTY_CANASTA_BONUS: i32 = 300;
/// Points per red three when the team does not hold all four.
pub const RED_THREE_POINTS: i32 = 300;
/// Points for holding all four red threes (instead of 4×300).
pub const ALL_RED_THREES_POINTS: i32 = 800;
/// Bonus awarded to the team that went out.
pub const GOING_OUT_BONUS: i32 = 100;
/// Cards in a canasta meld.
pub const CANASTA_SIZE: usize = 7;

/// Partnership of a seat: seats 0+2 are team 0, seats 1+3 team 1.
pub fn team_of(player: usize) -> usize {
    player % 2
}

/// The other seat on the same partnership.
pub fn partner_of(player: usize) -> usize {
    (player + 2) % NUM_PLAYERS
}

/// Display name used in the event log / GUI.
pub fn player_name(player: usize) -> &'static str {
    match player {
        0 => "You",
        1 => "Right",
        2 => "Partner",
        3 => "Left",
        _ => "Player",
    }
}

/// Minimum points a team's first meld of a hand must total, based on
/// its match score so far (classic canasta thresholds).
pub fn minimum_meld(team_score: i32) -> i32 {
    if team_score < 1500 {
        50
    } else if team_score < 3000 {
        90
    } else {
        120
    }
}

/// Where the current player is in their turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Must draw (stock or pile) first.
    Draw,
    /// May meld freely, then must discard (or go out).
    Meld,
    /// Hand finished; call `next_hand` for the next deal.
    HandOver,
    /// Match finished; call `next_hand` to start a fresh match.
    MatchOver,
}

/// A team meld: cards of one rank plus any wild cards added to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meld {
    pub rank: Rank,
    pub cards: Vec<Card>,
}

impl Meld {
    pub fn new(rank: Rank, cards: Vec<Card>) -> Meld {
        Meld { rank, cards }
    }

    /// Cards of the meld's own rank.
    pub fn natural_count(&self) -> usize {
        self.cards.iter().filter(|c| c.rank == self.rank).count()
    }

    pub fn wild_count(&self) -> usize {
        self.cards.iter().filter(|c| c.is_wild()).count()
    }

    pub fn is_canasta(&self) -> bool {
        self.cards.len() >= CANASTA_SIZE
    }

    /// A canasta with no wild cards.
    pub fn is_clean(&self) -> bool {
        self.is_canasta() && self.wild_count() == 0
    }

    /// Card points plus the canasta bonus when complete.
    pub fn points(&self) -> i32 {
        let card_points: i32 = self.cards.iter().map(|c| c.points()).sum();
        if self.is_canasta() {
            card_points
                + if self.is_clean() {
                    CLEAN_CANASTA_BONUS
                } else {
                    DIRTY_CANASTA_BONUS
                }
        } else {
            card_points
        }
    }
}

/// Why an action was rejected. The GUI shows these messages verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanastaError {
    /// The hand (or match) is already over.
    HandOver,
    /// Action needs the draw phase, but the player already drew.
    NotDrawPhase,
    /// Action needs the meld phase, but the player has not drawn yet.
    NotMeldPhase,
    /// A named card (one copy) is not in the current player's hand.
    CardNotInHand(Card),
    /// The selection is not a legal meld (reason included).
    InvalidMeld(String),
    /// First meld of the hand must total at least `needed` points.
    BelowMinimum { needed: i32, actual: i32 },
    /// Pile top is a black three; the pile may not be taken.
    PileTopBlackThree,
    /// Pile is frozen and the hand holds no natural pair for its top.
    PileFrozenNeedsPair,
    /// The discard pile is empty.
    EmptyPile,
    /// Dumping the last card(s) is only legal when going out.
    WouldEmptyHand,
    /// `next_hand` called mid-hand.
    HandInProgress,
}

impl std::fmt::Display for CanastaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CanastaError::HandOver => write!(f, "the hand is over"),
            CanastaError::NotDrawPhase => write!(f, "you have already drawn"),
            CanastaError::NotMeldPhase => write!(f, "draw first, then meld/discard"),
            CanastaError::CardNotInHand(card) => {
                write!(f, "{} is not in your hand", card.label())
            }
            CanastaError::InvalidMeld(why) => write!(f, "invalid meld: {why}"),
            CanastaError::BelowMinimum { needed, actual } => write!(
                f,
                "first meld must total at least {needed} points (this is {actual})"
            ),
            CanastaError::PileTopBlackThree => {
                write!(f, "pile top is a black three — it cannot be taken")
            }
            CanastaError::PileFrozenNeedsPair => {
                write!(f, "pile is frozen — you need a natural pair to take it")
            }
            CanastaError::EmptyPile => write!(f, "the discard pile is empty"),
            CanastaError::WouldEmptyHand => {
                write!(f, "you cannot empty your hand unless you can go out")
            }
            CanastaError::HandInProgress => write!(f, "the hand is still in progress"),
        }
    }
}

impl std::error::Error for CanastaError {}

/// Full canasta state: hands, stock, pile, melds and match scores.
#[derive(Clone, Debug)]
pub struct CanastaGame {
    pub hands: [Vec<Card>; NUM_PLAYERS],
    pub stock: Vec<Card>,
    pub discard_pile: Vec<Card>,
    pub pile_frozen: bool,
    pub melds: [Vec<Meld>; NUM_TEAMS],
    /// Red threes laid down per team (auto-laid on receipt).
    pub red_threes_down: [u8; NUM_TEAMS],
    /// Cumulative match scores per team.
    pub scores: [i32; NUM_TEAMS],
    pub hand_number: u32,
    pub current_player: usize,
    pub phase: Phase,
    /// Seat that went out to end the hand, if any.
    pub went_out: Option<usize>,
    /// Per-team scores from the most recently completed hand.
    pub last_hand_scores: Option<[i32; NUM_TEAMS]>,
    pub winner_team: Option<usize>,
    /// Human-readable history (most recent last), capped.
    pub log: Vec<String>,
    /// Whether each team has made its first meld this hand.
    meld_started: [bool; NUM_TEAMS],
    /// Whether the stock has already been replenished once from the
    /// discard pile this hand. A second exhaustion ends the hand
    /// (classic canasta ends the hand when the stock runs out for
    /// good; without this cap the reshuffle cycle can loop forever
    /// when the red threes are split between the teams).
    stock_reshuffled: bool,
    rng_state: u64,
}

impl CanastaGame {
    /// Start a fresh match (scores 0-0, hand 1) from `seed`.
    pub fn new_match(seed: u64) -> CanastaGame {
        let mut game = CanastaGame {
            hands: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            stock: Vec::new(),
            discard_pile: Vec::new(),
            pile_frozen: false,
            melds: [Vec::new(), Vec::new()],
            red_threes_down: [0, 0],
            scores: [0, 0],
            hand_number: 1,
            current_player: 0,
            phase: Phase::Draw,
            went_out: None,
            last_hand_scores: None,
            winner_team: None,
            log: Vec::new(),
            meld_started: [false, false],
            stock_reshuffled: false,
            rng_state: if seed == 0 {
                0x853c_49e6_748f_ea9b
            } else {
                seed
            },
        };
        game.deal_hand();
        game
    }

    /// xorshift64* — tiny deterministic RNG (same style as marbles).
    fn next_rng(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn log(&mut self, message: String) {
        if self.log.len() >= 100 {
            self.log.drain(..50);
        }
        self.log.push(message);
    }

    pub fn current_team(&self) -> usize {
        team_of(self.current_player)
    }

    /// Most recent event-log lines (oldest first), for the GUI ticker.
    pub fn recent_log(&self, n: usize) -> &[String] {
        let start = self.log.len().saturating_sub(n);
        &self.log[start..]
    }

    /// Whether the team has melded at least once this hand (minimum
    /// meld gate cleared).
    pub fn team_has_melded(&self, team: usize) -> bool {
        self.meld_started[team]
    }

    /// Top card of the discard pile, if any.
    pub fn top_discard(&self) -> Option<Card> {
        self.discard_pile.last().copied()
    }

    /// Deal a fresh hand: shuffle two decks, deal 11 each, turn up the
    /// discard pile (burying red threes/wilds underneath), and lay
    /// down any red threes dealt (with replacements).
    fn deal_hand(&mut self) {
        let mut rng = || self.next_rng();
        let mut deck = new_deck(&mut rng);
        for hand in &mut self.hands {
            hand.clear();
            for _ in 0..HAND_SIZE {
                if let Some(card) = deck.pop() {
                    hand.push(card);
                }
            }
        }
        self.stock = deck;
        self.discard_pile.clear();
        self.pile_frozen = false;
        self.melds = [Vec::new(), Vec::new()];
        self.red_threes_down = [0, 0];
        self.meld_started = [false, false];
        self.stock_reshuffled = false;
        self.went_out = None;
        self.last_hand_scores = None;
        self.turn_up_pile();
        for player in 0..NUM_PLAYERS {
            self.lay_red_threes(player);
        }
        // Hand 1 is led by seat 0 (the human); leadership rotates.
        self.current_player = ((self.hand_number - 1) % NUM_PLAYERS as u32) as usize;
        self.phase = Phase::Draw;
        self.log(format!(
            "Hand {} dealt. {} to lead.",
            self.hand_number,
            player_name(self.current_player)
        ));
    }

    /// Turn the first card(s) up onto the discard pile. Red threes,
    /// 2s and jokers are buried underneath the first plain card (a
    /// buried wild card freezes the pile, per the classic rule).
    fn turn_up_pile(&mut self) {
        let mut buried: Vec<Card> = Vec::new();
        let mut buried_wild = false;
        loop {
            match self.stock.pop() {
                Some(card) if card.is_red_three() || card.is_wild() => {
                    if card.is_wild() {
                        buried_wild = true;
                    }
                    buried.push(card);
                }
                Some(card) => {
                    self.discard_pile.extend(buried);
                    self.discard_pile.push(card);
                    break;
                }
                None => break,
            }
        }
        self.pile_frozen = buried_wild;
    }

    /// Move any red threes in `player`'s hand to their team's
    /// red-three area, drawing replacements from the stock (which
    /// may themselves be red threes, hence the loop).
    fn lay_red_threes(&mut self, player: usize) {
        while let Some(pos) = self.hands[player].iter().position(|c| c.is_red_three()) {
            self.hands[player].remove(pos);
            let team = team_of(player);
            self.red_threes_down[team] += 1;
            let Some(card) = self.stock.pop() else { break };
            self.hands[player].push(card);
        }
        sort_hand(&mut self.hands[player]);
    }

    fn check_phase(&self, phase: Phase) -> Result<(), CanastaError> {
        match self.phase {
            Phase::HandOver | Phase::MatchOver => Err(CanastaError::HandOver),
            p if p == phase => Ok(()),
            Phase::Draw => Err(CanastaError::NotMeldPhase),
            Phase::Meld => Err(CanastaError::NotDrawPhase),
        }
    }

    /// Whether the team may go out right now: all four red threes down
    /// and at least one complete canasta.
    pub fn can_go_out(&self, team: usize) -> bool {
        self.red_threes_down[team] == 4 && self.melds[team].iter().any(|m| m.is_canasta())
    }

    /// Naturals of `rank` in a hand (wild cards excluded).
    pub fn natural_count(hand: &[Card], rank: Rank) -> usize {
        hand.iter().filter(|c| c.rank == rank).count()
    }

    /// Wild cards (2s and jokers) in a hand.
    pub fn wild_count(hand: &[Card]) -> usize {
        hand.iter().filter(|c| c.is_wild()).count()
    }

    /// Why the pile cannot be taken by `player` right now, if so.
    /// Shared by `draw_from_pile` and the AI's draw decision.
    pub fn pile_block_reason(&self, player: usize) -> Option<CanastaError> {
        let top = self.top_discard()?;
        if top.is_black_three() {
            return Some(CanastaError::PileTopBlackThree);
        }
        if self.pile_frozen {
            let hand = &self.hands[player];
            let ok = if top.is_wild() {
                Self::wild_count(hand) >= 2
            } else {
                Self::natural_count(hand, top.rank) >= 2
            };
            if !ok {
                return Some(CanastaError::PileFrozenNeedsPair);
            }
        }
        None
    }

    /// Take two cards from the stock (red three replacements may draw
    /// more). If the stock runs out, the discard pile (minus its top
    /// card) is shuffled into a new stock; if even that is impossible
    /// the hand ends dead, scoreless for going out.
    pub fn draw_from_stock(&mut self) -> Result<(), CanastaError> {
        self.check_phase(Phase::Draw)?;
        if self.stock.len() < 2 {
            self.replenish_stock();
            if self.phase != Phase::Draw {
                // Hand ended while replenishing (dead hand).
                return Err(CanastaError::HandOver);
            }
        }
        let player = self.current_player;
        for _ in 0..2 {
            match self.stock.pop() {
                Some(card) => self.hands[player].push(card),
                None => break,
            }
        }
        self.lay_red_threes(player);
        self.phase = Phase::Meld;
        self.log(format!(
            "{} draws from the stock ({} left).",
            player_name(player),
            self.stock.len()
        ));
        Ok(())
    }

    /// Take the whole discard pile. Blocked on a black-three top, and
    /// on a frozen pile without a natural pair (two wilds if the top
    /// card itself is wild).
    pub fn draw_from_pile(&mut self) -> Result<(), CanastaError> {
        self.check_phase(Phase::Draw)?;
        if self.discard_pile.is_empty() {
            return Err(CanastaError::EmptyPile);
        }
        let player = self.current_player;
        if let Some(err) = self.pile_block_reason(player) {
            return Err(err);
        }
        let taken = self.discard_pile.len();
        let pile = std::mem::take(&mut self.discard_pile);
        self.pile_frozen = false;
        self.hands[player].extend(pile);
        self.lay_red_threes(player);
        self.phase = Phase::Meld;
        self.log(format!(
            "{} takes the discard pile ({} cards).",
            player_name(player),
            taken
        ));
        Ok(())
    }

    /// When the stock is nearly gone, shuffle all but the top discard
    /// into a new stock — once per hand. A second exhaustion (or a
    /// pile too small to reshuffle) ends the hand dead.
    fn replenish_stock(&mut self) {
        if !self.stock_reshuffled && self.discard_pile.len() > 1 {
            self.stock_reshuffled = true;
            let Some(top) = self.discard_pile.pop() else {
                return;
            };
            self.stock.append(&mut self.discard_pile);
            let mut stock = std::mem::take(&mut self.stock);
            let mut rng = || self.next_rng();
            crate::card::shuffle(&mut stock, &mut rng);
            self.stock = stock;
            self.discard_pile.push(top);
            self.pile_frozen = false;
            self.log("Stock exhausted — discard pile reshuffled as stock.".into());
        } else {
            self.log("Stock exhausted for good — hand ends.".into());
            self.end_hand(None);
        }
    }

    /// Remove one copy of each card in `cards` from `hand`, or report
    /// the first missing one. Multiplicity-aware (two decks!).
    fn take_from_hand(hand: &mut Vec<Card>, cards: &[Card]) -> Result<(), CanastaError> {
        let mut remaining = hand.clone();
        for &card in cards {
            match remaining.iter().position(|c| *c == card) {
                Some(pos) => {
                    remaining.remove(pos);
                }
                None => return Err(CanastaError::CardNotInHand(card)),
            }
        }
        *hand = remaining;
        Ok(())
    }

    /// Lay a meld from the current player's hand. The selection's
    /// natural cards must share one meldable rank; wild cards may
    /// supplement. A new meld needs ≥2 naturals, ≥3 cards total and
    /// wilds ≤ naturals. Adding to an existing meld needs only the
    /// wilds ≤ naturals cap (wild-only additions attach to the meld
    /// with the most naturals). A team's first meld of the hand must
    /// total the minimum for its score. Melds belonging to the team
    /// are shared with the partner.
    pub fn meld(&mut self, cards: &[Card]) -> Result<(), CanastaError> {
        self.check_phase(Phase::Meld)?;
        let player = self.current_player;
        let team = team_of(player);

        // Classify the selection.
        if cards.iter().any(|c| c.rank == Rank::Three) {
            return Err(CanastaError::InvalidMeld("threes cannot be melded".into()));
        }
        let naturals: Vec<Card> = cards.iter().copied().filter(|c| !c.is_wild()).collect();
        let wilds: Vec<Card> = cards.iter().copied().filter(|c| c.is_wild()).collect();

        let target_rank = match naturals.first() {
            Some(card) => {
                let rank = card.rank;
                if !rank.is_meldable() {
                    return Err(CanastaError::InvalidMeld(
                        "only ranks 4 through Ace can head a meld".into(),
                    ));
                }
                if !naturals.iter().all(|c| c.rank == rank) {
                    return Err(CanastaError::InvalidMeld(
                        "a meld is one rank plus wild cards".into(),
                    ));
                }
                Some(rank)
            }
            None => None,
        };

        // Locate (or rule out) the existing meld this selection joins.
        let existing_idx = match target_rank {
            Some(rank) => self.melds[team].iter().position(|m| m.rank == rank),
            None => {
                // Wild-only addition: biggest meld by natural count.
                self.melds[team]
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, m)| m.natural_count())
                    .map(|(idx, _)| idx)
            }
        };

        // Shape rules.
        match (target_rank, existing_idx) {
            (Some(_), None) => {
                if naturals.len() < 2 {
                    return Err(CanastaError::InvalidMeld(
                        "a new meld needs at least two natural cards".into(),
                    ));
                }
                if cards.len() < 3 {
                    return Err(CanastaError::InvalidMeld(
                        "a meld needs at least three cards".into(),
                    ));
                }
                if wilds.len() > naturals.len() {
                    return Err(CanastaError::InvalidMeld(
                        "a meld cannot have more wild cards than naturals".into(),
                    ));
                }
            }
            (_, Some(idx)) => {
                let meld = &self.melds[team][idx];
                if meld.natural_count() + naturals.len() < meld.wild_count() + wilds.len() {
                    return Err(CanastaError::InvalidMeld(
                        "wild cards cannot outnumber naturals in a meld".into(),
                    ));
                }
            }
            (None, None) => {
                return Err(CanastaError::InvalidMeld(
                    "wild cards need a meld to join".into(),
                ));
            }
        }

        // Minimum first meld for the team this hand.
        if !self.meld_started[team] {
            let needed = minimum_meld(self.scores[team]);
            let actual: i32 = cards.iter().map(|c| c.points()).sum();
            if actual < needed {
                return Err(CanastaError::BelowMinimum { needed, actual });
            }
        }

        // Everything still in the hand after this meld?
        let empties_hand = cards.len() >= self.hands[player].len();
        if empties_hand && !self.can_go_out(team) {
            return Err(CanastaError::WouldEmptyHand);
        }

        // Apply.
        Self::take_from_hand(&mut self.hands[player], cards)?;
        let rank = match (target_rank, existing_idx) {
            (Some(rank), _) => rank,
            (None, Some(idx)) => self.melds[team][idx].rank,
            (None, None) => {
                return Err(CanastaError::InvalidMeld(
                    "wild cards need a meld to join".into(),
                ));
            }
        };
        match existing_idx {
            Some(idx) => self.melds[team][idx].cards.extend_from_slice(cards),
            None => self.melds[team].push(Meld::new(rank, cards.to_vec())),
        }
        self.meld_started[team] = true;
        sort_hand(&mut self.hands[player]);

        let meld_cards = existing_idx.map_or_else(
            || &self.melds[team][self.melds[team].len() - 1],
            |idx| &self.melds[team][idx],
        );
        let canasta_note = if meld_cards.is_canasta() {
            if meld_cards.is_clean() {
                " — clean canasta!"
            } else {
                " — canasta!"
            }
        } else {
            ""
        };
        self.log(format!(
            "{} melds {}{}.",
            player_name(player),
            meld_cards_label(meld_cards),
            canasta_note
        ));

        if self.hands[player].is_empty() {
            self.end_hand(Some(player));
        }
        Ok(())
    }

    /// Discard one card to end the turn. Discarding a wild card
    /// freezes the pile. Discarding the last card goes out (legal
    /// only when `can_go_out`).
    pub fn discard(&mut self, card: Card) -> Result<(), CanastaError> {
        self.check_phase(Phase::Meld)?;
        let player = self.current_player;
        let team = team_of(player);
        if !self.hands[player].contains(&card) {
            return Err(CanastaError::CardNotInHand(card));
        }
        if self.hands[player].len() == 1 && !self.can_go_out(team) {
            return Err(CanastaError::WouldEmptyHand);
        }

        Self::take_from_hand(&mut self.hands[player], &[card])?;
        self.discard_pile.push(card);
        if card.is_wild() {
            self.pile_frozen = true;
        }
        sort_hand(&mut self.hands[player]);

        if self.hands[player].is_empty() {
            self.log(format!("{} goes out!", player_name(player)));
            self.end_hand(Some(player));
            return Ok(());
        }

        self.log(format!(
            "{} discards {}.",
            player_name(player),
            card.label()
        ));
        self.current_player = (player + 1) % NUM_PLAYERS;
        self.phase = Phase::Draw;
        Ok(())
    }

    /// Score the finished hand for both teams (points only; match
    /// totals are applied by `end_hand`).
    pub fn score_hand(&self, went_out: Option<usize>) -> [i32; NUM_TEAMS] {
        let mut scores = [0, 0];
        for team in 0..NUM_TEAMS {
            let mut pts: i32 = self.melds[team].iter().map(|m| m.points()).sum();
            pts += match self.red_threes_down[team] {
                4 => ALL_RED_THREES_POINTS,
                n => RED_THREE_POINTS * i32::from(n),
            };
            for player in [team, team + NUM_TEAMS] {
                for card in &self.hands[player] {
                    pts -= if card.is_red_three() {
                        300
                    } else {
                        card.points()
                    };
                }
            }
            if went_out.is_some_and(|p| team_of(p) == team) {
                pts += GOING_OUT_BONUS;
            }
            scores[team] = pts;
        }
        scores
    }

    /// Close the hand: bank the scores and check for a match winner.
    fn end_hand(&mut self, went_out: Option<usize>) {
        self.went_out = went_out;
        let hand_scores = self.score_hand(went_out);
        self.last_hand_scores = Some(hand_scores);
        self.scores[0] += hand_scores[0];
        self.scores[1] += hand_scores[1];
        let (s0, s1) = (self.scores[0], self.scores[1]);
        let tied_at_target = s0 >= MATCH_TARGET_SCORE && s1 >= MATCH_TARGET_SCORE && s0 == s1;
        if (s0 >= MATCH_TARGET_SCORE || s1 >= MATCH_TARGET_SCORE) && !tied_at_target {
            self.winner_team = Some(if s0 >= s1 { 0 } else { 1 });
            self.phase = Phase::MatchOver;
            self.log(format!(
                "Match over — {} wins {} to {}!",
                if self.winner_team == Some(0) {
                    "you and partner"
                } else {
                    "the opponents"
                },
                s0,
                s1
            ));
        } else {
            self.phase = Phase::HandOver;
            self.log(format!(
                "Hand scores — you+partner {} · opponents {}. Match: {}–{}.",
                hand_scores[0], hand_scores[1], s0, s1
            ));
        }
    }

    /// Advance after a finished hand: next deal, or a fresh match
    /// once the previous one ended.
    pub fn next_hand(&mut self) -> Result<(), CanastaError> {
        match self.phase {
            Phase::HandOver => {
                self.hand_number += 1;
                self.deal_hand();
                Ok(())
            }
            Phase::MatchOver => {
                self.scores = [0, 0];
                self.hand_number = 1;
                self.winner_team = None;
                self.deal_hand();
                Ok(())
            }
            _ => Err(CanastaError::HandInProgress),
        }
    }

    // __PART3__
}

/// Compact meld label for the log, e.g. `KKK` or `7×K` incl. wilds
/// shown as `+J`/`+2` suffixes.
fn meld_cards_label(meld: &Meld) -> String {
    format!("{}×{}", meld.natural_count(), meld.rank.label())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Suit;

    fn card(suit: Suit, rank: Rank) -> Card {
        Card::new(suit, rank)
    }

    /// A game in Meld phase, current player 0, with `hand` as seat 0's
    /// cards and everything else cleared/scores preset by the caller.
    fn game_in_meld(hand: Vec<Card>) -> CanastaGame {
        let mut game = CanastaGame::new_match(7);
        game.hands[0] = hand;
        game.current_player = 0;
        game.phase = Phase::Meld;
        game
    }

    #[test]
    fn initial_deal_has_all_108_cards_accounted_for() {
        let game = CanastaGame::new_match(42);
        assert_eq!(game.phase, Phase::Draw);
        assert_eq!(game.current_player, 0, "hand 1 led by seat 0");
        let total: usize = game.hands.iter().map(|h| h.len()).sum::<usize>()
            + game.stock.len()
            + game.discard_pile.len()
            + game
                .red_threes_down
                .iter()
                .map(|&n| n as usize)
                .sum::<usize>();
        assert_eq!(total, 108);
        assert!(!game.discard_pile.is_empty());
        // Everyone holds 11 cards (red threes are replaced).
        for hand in &game.hands {
            assert_eq!(hand.len(), HAND_SIZE);
            assert!(hand.iter().all(|c| !c.is_red_three()));
        }
    }

    #[test]
    fn red_threes_are_laid_down_with_replacement() {
        let mut game = CanastaGame::new_match(7);
        let before = game.red_threes_down[0];
        game.hands[0].push(card(Suit::Hearts, Rank::Three));
        game.lay_red_threes(0);
        assert_eq!(game.red_threes_down[0], before + 1);
        assert!(game.hands[0].iter().all(|c| !c.is_red_three()));
    }

    #[test]
    fn new_meld_shape_rules() {
        let k = |s: Suit| card(s, Rank::King);
        // Two naturals + nothing else: only two cards.
        let mut game = game_in_meld(vec![
            k(Suit::Spades),
            k(Suit::Hearts),
            card(Suit::Clubs, Rank::Seven),
        ]);
        assert!(matches!(
            game.meld(&[k(Suit::Spades), k(Suit::Hearts)]),
            Err(CanastaError::InvalidMeld(_))
        ));
        // One natural + two wilds: new meld needs two naturals.
        let mut game = game_in_meld(vec![
            k(Suit::Spades),
            Card::joker(),
            Card::joker(),
            card(Suit::Clubs, Rank::Seven),
        ]);
        game.scores[0] = 0;
        assert!(matches!(
            game.meld(&[k(Suit::Spades), Card::joker(), Card::joker()]),
            Err(CanastaError::InvalidMeld(_))
        ));
        // Three naturals of mixed... same rank melds fine if it also
        // clears the 50-point first-meld minimum (KKK+2 = 50).
        let mut game = game_in_meld(vec![
            k(Suit::Spades),
            k(Suit::Hearts),
            k(Suit::Diamonds),
            card(Suit::Clubs, Rank::Two),
            card(Suit::Clubs, Rank::Seven),
        ]);
        game.meld(&[
            k(Suit::Spades),
            k(Suit::Hearts),
            k(Suit::Diamonds),
            card(Suit::Clubs, Rank::Two),
        ])
        .expect("KKK+2 totals 50 and is a legal first meld");
        assert_eq!(game.melds[0].len(), 1);
        assert_eq!(game.melds[0][0].natural_count(), 3);
        assert_eq!(game.melds[0][0].wild_count(), 1);
    }

    #[test]
    fn first_meld_minimum_is_enforced() {
        let seven = |s: Suit| card(s, Rank::Seven);
        let mut game = game_in_meld(vec![
            seven(Suit::Spades),
            seven(Suit::Hearts),
            seven(Suit::Diamonds),
            card(Suit::Clubs, Rank::Nine),
        ]);
        // 777 = 15 points < 50 minimum at score 0.
        let err = game
            .meld(&[
                seven(Suit::Spades),
                seven(Suit::Hearts),
                seven(Suit::Diamonds),
            ])
            .unwrap_err();
        assert_eq!(
            err,
            CanastaError::BelowMinimum {
                needed: 50,
                actual: 15
            }
        );
        // After the team has melded once, small melds are fine.
        game.meld_started[0] = true;
        game.meld(&[
            seven(Suit::Spades),
            seven(Suit::Hearts),
            seven(Suit::Diamonds),
        ])
        .expect("minimum cleared after first meld");
    }

    #[test]
    fn wilds_cannot_outnumber_naturals_when_adding() {
        let k = |s: Suit| card(s, Rank::King);
        let mut game = game_in_meld(vec![
            k(Suit::Spades),
            k(Suit::Hearts),
            k(Suit::Diamonds),
            Card::joker(),
            Card::joker(),
            card(Suit::Clubs, Rank::Four),
        ]);
        game.meld_started[0] = true;
        game.meld(&[k(Suit::Spades), k(Suit::Hearts), k(Suit::Diamonds)])
            .unwrap();
        // 3 naturals + 2 jokers is legal (2 ≤ 3).
        game.meld(&[Card::joker(), Card::joker()]).unwrap();
        assert_eq!(game.melds[0][0].wild_count(), 2);
    }

    #[test]
    fn discard_ends_turn_and_wild_discard_freezes_pile() {
        let mut game = game_in_meld(vec![
            card(Suit::Clubs, Rank::Five),
            card(Suit::Spades, Rank::Two),
            card(Suit::Hearts, Rank::Nine),
        ]);
        game.discard(card(Suit::Spades, Rank::Two)).unwrap();
        assert!(game.pile_frozen);
        assert_eq!(game.current_player, 1);
        assert_eq!(game.phase, Phase::Draw);
        assert_eq!(game.top_discard(), Some(card(Suit::Spades, Rank::Two)));
    }

    #[test]
    fn cannot_discard_last_card_without_going_out_rights() {
        let mut game = game_in_meld(vec![card(Suit::Clubs, Rank::Five)]);
        assert_eq!(
            game.discard(card(Suit::Clubs, Rank::Five)),
            Err(CanastaError::WouldEmptyHand)
        );
    }

    #[test]
    fn frozen_pile_needs_natural_pair() {
        let mut game = CanastaGame::new_match(7);
        game.discard_pile = vec![card(Suit::Clubs, Rank::Nine)];
        game.pile_frozen = true;
        game.phase = Phase::Draw;
        game.current_player = 0;
        game.hands[0] = vec![card(Suit::Spades, Rank::Nine)];
        assert_eq!(
            game.draw_from_pile(),
            Err(CanastaError::PileFrozenNeedsPair)
        );
        game.hands[0].push(card(Suit::Diamonds, Rank::Nine));
        game.draw_from_pile().expect("pair unlocks the frozen pile");
        assert!(game.discard_pile.is_empty());
        assert!(!game.pile_frozen);
    }

    #[test]
    fn black_three_top_blocks_pile() {
        let mut game = CanastaGame::new_match(7);
        game.discard_pile = vec![card(Suit::Spades, Rank::Three)];
        game.phase = Phase::Draw;
        game.current_player = 0;
        assert_eq!(game.draw_from_pile(), Err(CanastaError::PileTopBlackThree));
    }

    #[test]
    fn going_out_by_discarding_last_card() {
        let mut game = game_in_meld(vec![card(Suit::Clubs, Rank::Five)]);
        game.red_threes_down[0] = 4;
        // A clean canasta of kings.
        game.melds[0].push(Meld::new(
            Rank::King,
            (0..7).map(|i| card(Suit::ALL[i % 4], Rank::King)).collect(),
        ));
        game.discard(card(Suit::Clubs, Rank::Five)).unwrap();
        assert_eq!(game.went_out, Some(0));
        assert_eq!(game.phase, Phase::HandOver);
        assert!(game.last_hand_scores.is_some());
        // +100 going-out bonus included in team 0's hand score.
        assert!(game.last_hand_scores.unwrap()[0] >= GOING_OUT_BONUS);
    }

    #[test]
    fn hand_scoring_counts_canastas_reds_and_dead_cards() {
        let mut game = CanastaGame::new_match(7);
        // Team 0: clean canasta of aces (7×20+500), dirty canasta of
        // kings + joker (7×10+50+300), all red threes, joker left in
        // hand (−50). Team 1: nothing melded, two cards left in hand.
        game.melds[0] = vec![
            Meld::new(
                Rank::Ace,
                (0..7).map(|i| card(Suit::ALL[i % 4], Rank::Ace)).collect(),
            ),
            Meld::new(
                Rank::King,
                [
                    (0..7)
                        .map(|i| card(Suit::ALL[i % 4], Rank::King))
                        .collect::<Vec<_>>(),
                    vec![Card::joker()],
                ]
                .concat(),
            ),
        ];
        game.red_threes_down = [4, 1];
        game.hands[0] = vec![Card::joker()];
        game.hands[2] = vec![];
        game.hands[1] = vec![card(Suit::Clubs, Rank::Nine)]; // −10
        game.hands[3] = vec![card(Suit::Clubs, Rank::Eight)]; // −10
        let scores = game.score_hand(Some(0));
        // 640 + 420 + 800 − 50 + 100 = 1910
        assert_eq!(scores[0], 1910);
        // 0 melds + 300 (one red three) − 10 − 10 = 280
        assert_eq!(scores[1], 280);
    }

    #[test]
    fn stock_replenishes_from_pile_and_dead_hand_ends() {
        let mut game = CanastaGame::new_match(7);
        game.stock = vec![card(Suit::Clubs, Rank::Four)];
        game.discard_pile = (0..5)
            .map(|i| card(Suit::ALL[i % 4], Rank::Seven))
            .collect();
        game.phase = Phase::Draw;
        game.current_player = 0;
        let hand_before = game.hands[0].len();
        // Stock < 2 triggers reshuffle of pile-minus-top into stock.
        game.draw_from_stock().unwrap();
        assert_eq!(game.discard_pile.len(), 1);
        assert!(game.stock.len() >= 2);
        assert_eq!(game.hands[0].len(), hand_before + 2);

        // Nothing to reshuffle: hand ends dead.
        game.stock.clear();
        game.discard_pile.truncate(1);
        game.phase = Phase::Draw;
        let _ = game.draw_from_stock();
        assert_eq!(game.phase, Phase::HandOver);
        assert_eq!(game.went_out, None);
    }

    #[test]
    fn next_hand_rotates_and_match_resets() {
        let mut game = CanastaGame::new_match(7);
        assert_eq!(game.next_hand(), Err(CanastaError::HandInProgress));
        game.phase = Phase::HandOver;
        let leader_before = game.current_player;
        game.next_hand().unwrap();
        assert_eq!(game.hand_number, 2);
        assert_eq!(game.phase, Phase::Draw);
        assert_ne!(game.current_player, leader_before); // rotated (unless 4-cycle edge)

        game.scores = [5100, 1200];
        game.phase = Phase::MatchOver;
        game.next_hand().unwrap();
        assert_eq!(game.scores, [0, 0]);
        assert_eq!(game.hand_number, 1);
    }

    #[test]
    fn match_ends_when_a_team_reaches_target() {
        let mut game = game_in_meld(vec![card(Suit::Clubs, Rank::Five)]);
        game.scores = [4950, 1000];
        game.red_threes_down[0] = 4;
        game.melds[0].push(Meld::new(
            Rank::Queen,
            (0..7)
                .map(|i| card(Suit::ALL[i % 4], Rank::Queen))
                .collect(),
        ));
        game.discard(card(Suit::Clubs, Rank::Five)).unwrap();
        assert_eq!(game.phase, Phase::MatchOver);
        assert_eq!(game.winner_team, Some(0));
        assert!(game.scores[0] >= MATCH_TARGET_SCORE);
    }
}
