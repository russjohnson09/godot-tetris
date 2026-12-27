//! `KlondikeCore` Godot 3 GDNative node: the headless logic half of
//! the Godot Klondike front-end in `godot/board_games`, ported from
//! `rust/klondike/klondike_godot` (the Godot 4 GDExtension) so the
//! project can run on GLES2.
//!
//! All rules live in `klondike_core` (see `rust/klondike/core` and
//! `docs/KLONDIKE_SOLITAIRE_RULES.MD`); this node owns a
//! [`KlondikeGame`], a click-selection model, and end-of-game
//! detection, and exposes them to GDScript through `#[method]`s and
//! signals. Every piece of presentation — card textures, pile
//! layout, highlights, win/lose overlay — lives in the Godot scenes
//! (`godot/board_games/klondike/`), so restyling never touches Rust.
//!
//! Interaction model (mirrors the ggez app): click a card to pick it
//! up (only movable cards select — a valid descending alternating
//! tableau run, the waste top, or a foundation top when retreat is
//! enabled), then click a destination pile or foundation to drop it.
//! Clicking the stock draws; Undo reverses the last action; Auto
//! sweeps waste/tableau tops to the foundations.
//!
//! Signals emitted: `board_changed` (positions or selection changed —
//! scenes rebuild from the query methods) and `game_over(won)` (the
//! deal ended, exactly once per end state).

use std::time::{SystemTime, UNIX_EPOCH};

use gdnative::prelude::*;

use klondike_core::{apply_move, is_valid_sequence, Autoplay, Card, GameConfig, KlondikeGame, Source};

/// The cards currently picked up, waiting for a destination click.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    /// Waste top card.
    Waste,
    /// Face-up run of tableau pile `pile` starting at card `start`.
    Tableau { pile: usize, start: usize },
    /// Top card of foundation `pile` (only when foundation retreat
    /// is enabled in the game config).
    Foundation(usize),
}

impl Selection {
    fn source(self) -> Source {
        match self {
            Selection::Waste => Source::Waste,
            Selection::Tableau { pile, start } => Source::Tableau { pile, start },
            Selection::Foundation(pile) => Source::Foundation(pile),
        }
    }
}

#[derive(NativeClass)]
#[inherit(Node)]
#[register_with(Self::register_signals)]
pub struct KlondikeCore {
    game: KlondikeGame,
    selection: Option<Selection>,
    /// True while the current position is won or lost, so `game_over`
    /// fires once per end state (undo back into play re-arms it).
    ended: bool,
    /// Greedy autoplay player; reset whenever the deal is replaced or
    /// rewound so its visited-position memory matches the position.
    autoplay: Autoplay,
}

impl KlondikeCore {
    /// Rules the Godot front-end plays by: the casual defaults
    /// (draw 1, unlimited stock passes) plus foundation retreat —
    /// moving a foundation top card back to the tableau is a legal
    /// Klondike move.
    fn godot_config() -> GameConfig {
        GameConfig {
            allow_foundation_retreat: true,
            ..GameConfig::default()
        }
    }

    fn emit_board_changed(owner: &Node) {
        owner.emit_signal("board_changed", &[]);
    }

    /// Emit `game_over` on the transition into a won/lost position.
    fn check_end(&mut self, owner: &Node) {
        let over = self.game.is_won() || self.game.is_lost();
        if over && !self.ended {
            self.ended = true;
            owner.emit_signal("game_over", &[Variant::new(self.game.is_won())]);
        } else if !over {
            self.ended = false;
        }
    }

    /// Emit `board_changed` + end check after any state mutation.
    fn after_change(&mut self, owner: &Node) {
        Self::emit_board_changed(owner);
        self.check_end(owner);
    }

    /// Clear the pickup selection (new game, undo, or successful drop).
    fn clear_pickup(&mut self, owner: &Node) {
        if self.selection.take().is_some() {
            Self::emit_board_changed(owner);
        }
    }

    /// Whether `start..` of tableau pile `pile` is a movable run:
    /// non-empty and a valid descending alternating-color sequence.
    fn tableau_run_movable(&self, pile: usize, start: usize) -> bool {
        self.game
            .tableau
            .get(pile)
            .and_then(|cards| cards.get(start..))
            .is_some_and(|run| !run.is_empty() && is_valid_sequence(run))
    }

    /// Whether foundation `suit`'s top card can currently be picked
    /// up (requires foundation retreat in the game config).
    fn foundation_pickable(&self, suit: usize) -> bool {
        self.game.config.allow_foundation_retreat
            && self
                .game
                .foundations
                .get(suit)
                .is_some_and(|pile| !pile.is_empty())
    }

    /// Attempt `move` with the current selection; on success clears the
    /// selection and reports the change. Returns whether it happened.
    fn drop_with_selection(
        &mut self,
        owner: &Node,
        move_fn: impl FnOnce(&mut KlondikeGame, Source) -> bool,
    ) -> bool {
        let selection = match self.selection {
            Some(selection) => selection,
            None => return false,
        };
        if move_fn(&mut self.game, selection.source()) {
            self.selection = None;
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    /// The first card the current selection would move (waste top,
    /// bottom card of a picked tableau run, or foundation top).
    fn selected_card(&self) -> Option<Card> {
        match self.selection? {
            Selection::Waste => self.game.waste.last().copied(),
            Selection::Tableau { pile, start } => self
                .game
                .tableau
                .get(pile)
                .and_then(|cards| cards.get(start))
                .copied(),
            Selection::Foundation(pile) => self
                .game
                .foundations
                .get(pile)
                .and_then(|cards| cards.last())
                .copied(),
        }
    }

    /// A Dictionary describing one card for GDScript: rank, suit
    /// index/name, face state, the shared SVG file name under
    /// `res://assets/cards/`, a compact label, and colour.
    fn card_dict(card: &Card) -> Dictionary {
        let dict = Dictionary::new();
        dict.insert("rank", i64::from(card.rank));
        dict.insert("suit", card.suit.index() as i64);
        dict.insert("suit_name", card.suit.name());
        dict.insert("face_up", card.face_up);
        dict.insert("svg", card.svg_filename());
        dict.insert("label", card.label());
        dict.insert("is_red", card.is_red());
        dict.into_shared()
    }

    fn empty_dict() -> Dictionary {
        Dictionary::new().into_shared()
    }
}

#[methods]
impl KlondikeCore {
    fn register_signals(builder: &ClassBuilder<Self>) {
        // Positions or selection changed; board/HUD scenes rebuild
        // from the query methods.
        builder.signal("board_changed").done();
        // The deal ended; `won` is true on a win, false on a dead
        // board (no legal moves).
        builder
            .signal("game_over")
            .with_param_default("won", Variant::new(false))
            .done();
    }

    fn new(_owner: &Node) -> Self {
        Self {
            game: KlondikeGame::empty(Self::godot_config()),
            selection: None,
            ended: false,
            autoplay: Autoplay::new(),
        }
    }

    // -- Game lifecycle ------------------------------------------

    /// Start a fresh shuffled game. `seed` 0 picks a seed from the
    /// system clock; any other value deals deterministically.
    #[method]
    fn new_game(&mut self, #[base] owner: &Node, seed: i64) {
        let seed = if seed == 0 {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9E37_79B9_7F4A_7C15)
        } else {
            seed as u64
        };
        self.game = KlondikeGame::new_game(Self::godot_config(), seed);
        self.selection = None;
        self.ended = false;
        self.autoplay = Autoplay::new();
        self.after_change(owner);
    }

    /// Install the debug position that is exactly one foundation
    /// move from winning (51 cards up, King of Spades face-up on
    /// tableau pile 0). For exercising win handling without playing
    /// a full deal — see `KlondikeGame::set_debug_one_move_from_win`.
    #[method]
    fn debug_one_move_from_win(&mut self, #[base] owner: &Node) {
        self.game.set_debug_one_move_from_win();
        self.selection = None;
        self.ended = false;
        self.autoplay = Autoplay::new();
        self.after_change(owner);
    }

    /// Install the debug position one waste-to-tableau move away from
    /// the fully open endgame (`can_auto_finish`): every card face-up,
    /// stock empty, and a lone waste card that must first land on a
    /// tableau pile. For exercising the "Auto check" button — see
    /// `KlondikeGame::set_debug_one_move_from_auto_finish`.
    #[method]
    fn debug_one_move_from_auto_finish(&mut self, #[base] owner: &Node) {
        self.game.set_debug_one_move_from_auto_finish();
        self.selection = None;
        self.ended = false;
        self.autoplay = Autoplay::new();
        self.after_change(owner);
    }

    /// Draw from the stock (or redeal the waste when the stock is
    /// empty). Returns whether a card turned.
    #[method]
    fn click_stock(&mut self, #[base] owner: &Node) -> bool {
        if self.game.draw_from_stock() {
            self.clear_pickup(owner);
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    /// Reverse the last successful action. Returns whether there was
    /// anything to undo.
    #[method]
    fn undo(&mut self, #[base] owner: &Node) -> bool {
        if self.game.undo() {
            self.selection = None;
            self.autoplay = Autoplay::new();
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    /// Sweep every waste/tableau top card that legally fits a
    /// foundation, one undoable step per card. Returns the count.
    #[method]
    fn auto_to_foundations(&mut self, #[base] owner: &Node) -> i64 {
        let moved = self.game.auto_to_foundations();
        if moved > 0 {
            self.clear_pickup(owner);
            self.after_change(owner);
        }
        moved as i64
    }

    /// Whether the deal reached the fully open endgame — stock and
    /// waste empty, no face-down tableau card — so an "Auto check"
    /// button may be offered (see `KlondikeGame::can_auto_finish`).
    #[method]
    fn can_auto_finish(&self) -> bool {
        self.game.can_auto_finish()
    }

    /// Apply the greedy autoplay AI's next move (see
    /// `klondike_core::ai`). Returns whether a move was applied;
    /// false means the AI is finished — the game is won or every
    /// remaining move revisits a known position.
    #[method]
    fn autoplay_step(&mut self, #[base] owner: &Node) -> bool {
        let mv = match self.autoplay.next_move(&self.game) {
            Some(mv) => mv,
            None => return false,
        };
        if apply_move(&mut self.game, mv) {
            self.clear_pickup(owner);
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    // -- Picking up cards ----------------------------------------

    /// Pick up the waste top card (toggles off if already picked).
    /// Returns whether the selection changed.
    #[method]
    fn pick_waste(&mut self, #[base] owner: &Node) -> bool {
        if self.game.waste.is_empty() {
            return false;
        }
        self.pick(owner, Selection::Waste)
    }

    /// Pick up the run of tableau pile `pile` starting at card
    /// `index`, when it is a valid movable sequence (face-up,
    /// descending, alternating colours). Face-down cards and
    /// mid-run starts that break the sequence cannot be picked.
    /// Returns whether the selection changed.
    #[method]
    fn pick_tableau(&mut self, #[base] owner: &Node, pile: i64, index: i64) -> bool {
        let (pile, index) = (pile as usize, index as usize);
        if !self.tableau_run_movable(pile, index) {
            return false;
        }
        self.pick(owner, Selection::Tableau { pile, start: index })
    }

    /// Pick up the top card of foundation `suit` — only possible
    /// when the game config allows foundation retreat (this
    /// front-end enables it; the core's own default is off).
    /// Returns whether the selection changed.
    #[method]
    fn pick_foundation(&mut self, #[base] owner: &Node, suit: i64) -> bool {
        let suit = suit as usize;
        if !self.foundation_pickable(suit) {
            return false;
        }
        self.pick(owner, Selection::Foundation(suit))
    }

    /// Shared pick logic: same source toggles the selection off,
    /// a different source replaces it.
    fn pick(&mut self, owner: &Node, selection: Selection) -> bool {
        if self.selection == Some(selection) {
            self.selection = None;
        } else {
            self.selection = Some(selection);
        }
        Self::emit_board_changed(owner);
        true
    }

    #[method]
    fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    /// The current pickup as {"kind", "pile", "start"}: kind is
    /// "waste" / "tableau" / "foundation" ("" when nothing picked);
    /// pile/start are the tableau/foundation indices involved
    /// (start is the first card index of a picked tableau run).
    #[method]
    fn get_selection(&self) -> Dictionary {
        let dict = Dictionary::new();
        match self.selection {
            Some(Selection::Waste) => {
                dict.insert("kind", "waste");
                dict.insert("pile", -1);
                dict.insert("start", -1);
            }
            Some(Selection::Tableau { pile, start }) => {
                dict.insert("kind", "tableau");
                dict.insert("pile", pile as i64);
                dict.insert("start", start as i64);
            }
            Some(Selection::Foundation(pile)) => {
                dict.insert("kind", "foundation");
                dict.insert("pile", pile as i64);
                dict.insert("start", -1);
            }
            None => {
                dict.insert("kind", "");
                dict.insert("pile", -1);
                dict.insert("start", -1);
            }
        }
        dict.into_shared()
    }

    /// Drop the picked-up cards onto tableau pile `dest`. Returns
    /// whether the move happened (selection kept on failure so the
    /// player can try another destination).
    #[method]
    fn drop_on_tableau(&mut self, #[base] owner: &Node, dest: i64) -> bool {
        // A tableau run cannot drop back onto its own pile.
        if matches!(self.selection, Some(Selection::Tableau { pile, .. }) if pile == dest as usize)
        {
            return false;
        }
        self.drop_with_selection(owner, |game, source| {
            game.move_to_tableau(source, dest as usize)
        })
    }

    /// Drop the picked-up single card onto foundation `suit` — the
    /// slot must match the card's own suit (foundations build one
    /// suit each). Returns whether the move happened.
    #[method]
    fn drop_on_foundation(&mut self, #[base] owner: &Node, suit: i64) -> bool {
        let matches = self
            .selection
            .and_then(|_| self.selected_card().map(|card| card.suit.index() as i64))
            == Some(suit);
        matches
            && self.drop_with_selection(owner, |game, source| {
                game.move_to_foundation(source)
            })
    }

    /// Cancel the current pickup without moving anything.
    #[method]
    fn clear_selection(&mut self, #[base] owner: &Node) {
        self.selection = None;
        Self::emit_board_changed(owner);
    }

    // -- State queries -------------------------------------------

    #[method]
    fn is_won(&self) -> bool {
        self.game.is_won()
    }

    #[method]
    fn is_lost(&self) -> bool {
        self.game.is_lost()
    }

    #[method]
    fn get_moves_made(&self) -> i64 {
        self.game.moves_made as i64
    }

    /// The seed the current deal was shuffled with, or -1 when the
    /// position didn't come from a seeded shuffle (debug layouts,
    /// positions built from an explicit deck).
    #[method]
    fn get_seed(&self) -> i64 {
        self.game
            .seed
            .and_then(|s| i64::try_from(s).ok())
            .unwrap_or(-1)
    }

    #[method]
    fn stock_count(&self) -> i64 {
        self.game.stock.len() as i64
    }

    /// Whether clicking the stock would do something: cards remain
    /// to draw, or the waste can be redealt as a new stock.
    #[method]
    fn can_draw_stock(&self) -> bool {
        !self.game.stock.is_empty() || self.game.can_redeal()
    }

    /// Number of cards in the waste pile.
    #[method]
    fn waste_len(&self) -> i64 {
        self.game.waste.len() as i64
    }

    /// Card at waste index `index` (0 = first turned); only the last
    /// index is playable. Empty Dictionary when out of range.
    #[method]
    fn waste_card(&self, index: i64) -> Dictionary {
        self.game
            .waste
            .get(index as usize)
            .map(Self::card_dict)
            .unwrap_or_else(Self::empty_dict)
    }

    /// Number of cards in tableau pile `pile`.
    #[method]
    fn tableau_len(&self, pile: i64) -> i64 {
        self.game.tableau.get(pile as usize).map_or(0, Vec::len) as i64
    }

    /// Card at tableau pile `pile`, card index `index` (0 = bottom).
    /// Empty Dictionary when out of range.
    #[method]
    fn tableau_card(&self, pile: i64, index: i64) -> Dictionary {
        self.game
            .tableau
            .get(pile as usize)
            .and_then(|cards| cards.get(index as usize))
            .map(Self::card_dict)
            .unwrap_or_else(Self::empty_dict)
    }

    /// Number of cards on foundation `suit`.
    #[method]
    fn foundation_len(&self, suit: i64) -> i64 {
        self.game.foundations.get(suit as usize).map_or(0, Vec::len) as i64
    }

    /// Card at foundation `suit`, index `index` (0 = bottom/ace).
    /// Empty Dictionary when out of range.
    #[method]
    fn foundation_card(&self, suit: i64, index: i64) -> Dictionary {
        self.game
            .foundations
            .get(suit as usize)
            .and_then(|cards| cards.get(index as usize))
            .map(Self::card_dict)
            .unwrap_or_else(Self::empty_dict)
    }

    /// Whether [Self::undo] would currently succeed.
    #[method]
    fn can_undo(&self) -> bool {
        self.game.can_undo()
    }
}

fn init(handle: InitHandle) {
    handle.add_class::<KlondikeCore>();
}

godot_init!(init);
