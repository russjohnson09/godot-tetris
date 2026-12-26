//! `KlondikeCore` Godot node: the headless logic half of the Godot
//! Klondike front-end in `godot/board_games`.
//!
//! All rules live in `klondike_core` (see `rust/klondike/core` and
//! `docs/KLONDIKE_SOLITAIRE_RULES.MD`); this node owns a
//! [`KlondikeGame`], a click-selection model, and end-of-game
//! detection, and exposes them to GDScript through `#[func]`s and
//! `#[signal]`s. Every piece of presentation — card textures, pile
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
//! scenes rebuild from the query funcs) and `game_over(won)` (the
//! deal ended, exactly once per end state).

// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// (176 bytes) but is generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use std::time::{SystemTime, UNIX_EPOCH};

use godot::builtin::{StringName, VarDictionary, Variant};
use godot::classes::{INode, Node};
use godot::prelude::*;

use klondike_core::{
    Autoplay, Card, GameConfig, KlondikeGame, Source, apply_move, is_valid_sequence,
};

struct KlondikeGodotExtension;

#[gdextension]
unsafe impl ExtensionLibrary for KlondikeGodotExtension {}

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

#[derive(GodotClass)]
#[class(base = Node)]
pub struct KlondikeCore {
    base: Base<Node>,
    game: KlondikeGame,
    selection: Option<Selection>,
    /// True while the current position is won or lost, so `game_over`
    /// fires once per end state (undo back into play re-arms it).
    ended: bool,
    /// Greedy autoplay player; reset whenever the deal is replaced or
    /// rewound so its visited-position memory matches the position.
    autoplay: Autoplay,
}

#[godot_api]
impl INode for KlondikeCore {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            game: KlondikeGame::empty(Self::godot_config()),
            selection: None,
            ended: false,
            autoplay: Autoplay::new(),
        }
    }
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

    fn emit(&mut self, signal_name: &str, args: &[Variant]) {
        let name = StringName::from(signal_name);
        self.base_mut().emit_signal(&name, args);
    }

    fn emit_board_changed(&mut self) {
        self.emit("board_changed", &[]);
    }

    /// Emit `game_over` on the transition into a won/lost position.
    fn check_end(&mut self) {
        let over = self.game.is_won() || self.game.is_lost();
        if over && !self.ended {
            self.ended = true;
            let won = self.game.is_won().to_variant();
            self.emit("game_over", &[won]);
        } else if !over {
            self.ended = false;
        }
    }

    /// Emit `board_changed` + end check after any state mutation.
    fn after_change(&mut self) {
        self.emit_board_changed();
        self.check_end();
    }

    /// Clear the pickup selection (new game, undo, or successful drop).
    fn clear_pickup(&mut self) {
        if self.selection.take().is_some() {
            self.emit_board_changed();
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
        move_fn: impl FnOnce(&mut KlondikeGame, Source) -> bool,
    ) -> bool {
        let Some(selection) = self.selection else {
            return false;
        };
        if move_fn(&mut self.game, selection.source()) {
            self.selection = None;
            self.after_change();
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
    fn card_dict(card: &Card) -> VarDictionary {
        let mut dict = VarDictionary::new();
        dict.set("rank", card.rank as i64);
        dict.set("suit", card.suit.index() as i64);
        dict.set("suit_name", card.suit.name());
        dict.set("face_up", card.face_up);
        dict.set("svg", card.svg_filename());
        dict.set("label", card.label());
        dict.set("is_red", card.is_red());
        dict
    }
}

#[godot_api]
impl KlondikeCore {
    /// GDScript signal: positions or selection changed; board/HUD
    /// scenes rebuild from the query funcs.
    #[signal]
    fn board_changed();

    /// GDScript signal: the deal ended; `won` is true on a win,
    /// false on a dead board (no legal moves).
    #[signal]
    fn game_over(won: bool);

    // -- Game lifecycle ------------------------------------------

    /// Start a fresh shuffled game. `seed` 0 picks a seed from the
    /// system clock; any other value deals deterministically.
    #[func]
    fn new_game(&mut self, seed: i64) {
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
        self.after_change();
    }

    /// Install the debug position that is exactly one foundation
    /// move from winning (51 cards up, King of Spades face-up on
    /// tableau pile 0). For exercising win handling without playing
    /// a full deal — see `KlondikeGame::set_debug_one_move_from_win`.
    #[func]
    fn debug_one_move_from_win(&mut self) {
        self.game.set_debug_one_move_from_win();
        self.selection = None;
        self.ended = false;
        self.autoplay = Autoplay::new();
        self.after_change();
    }

    /// Install the debug position one waste-to-tableau move away from
    /// the fully open endgame (`can_auto_finish`): every card face-up,
    /// stock empty, and a lone waste card that must first land on a
    /// tableau pile. For exercising the "Auto check" button — see
    /// `KlondikeGame::set_debug_one_move_from_auto_finish`.
    #[func]
    fn debug_one_move_from_auto_finish(&mut self) {
        self.game.set_debug_one_move_from_auto_finish();
        self.selection = None;
        self.ended = false;
        self.autoplay = Autoplay::new();
        self.after_change();
    }

    /// Draw from the stock (or redeal the waste when the stock is
    /// empty). Returns whether a card turned.
    #[func]
    fn click_stock(&mut self) -> bool {
        if self.game.draw_from_stock() {
            self.clear_pickup();
            self.after_change();
            true
        } else {
            false
        }
    }

    /// Reverse the last successful action. Returns whether there was
    /// anything to undo.
    #[func]
    fn undo(&mut self) -> bool {
        if self.game.undo() {
            self.selection = None;
            self.autoplay = Autoplay::new();
            self.after_change();
            true
        } else {
            false
        }
    }

    /// Sweep every waste/tableau top card that legally fits a
    /// foundation, one undoable step per card. Returns the count.
    #[func]
    fn auto_to_foundations(&mut self) -> i64 {
        let moved = self.game.auto_to_foundations();
        if moved > 0 {
            self.clear_pickup();
            self.after_change();
        }
        moved as i64
    }

    /// Whether the deal reached the fully open endgame — stock and
    /// waste empty, no face-down tableau card — so an "Auto check"
    /// button may be offered (see `KlondikeGame::can_auto_finish`).
    #[func]
    fn can_auto_finish(&self) -> bool {
        self.game.can_auto_finish()
    }

    /// Apply the greedy autoplay AI's next move (see
    /// `klondike_core::ai`). Returns whether a move was applied;
    /// false means the AI is finished — the game is won or every
    /// remaining move revisits a known position.
    #[func]
    fn autoplay_step(&mut self) -> bool {
        let Some(mv) = self.autoplay.next_move(&self.game) else {
            return false;
        };
        if apply_move(&mut self.game, mv) {
            self.clear_pickup();
            self.after_change();
            true
        } else {
            false
        }
    }

    // -- Picking up cards ----------------------------------------

    /// Pick up the waste top card (toggles off if already picked).
    /// Returns whether the selection changed.
    #[func]
    fn pick_waste(&mut self) -> bool {
        if self.game.waste.is_empty() {
            return false;
        }
        self.pick(Selection::Waste)
    }

    /// Pick up the run of tableau pile `pile` starting at card
    /// `index`, when it is a valid movable sequence (face-up,
    /// descending, alternating colours). Face-down cards and
    /// mid-run starts that break the sequence cannot be picked.
    /// Returns whether the selection changed.
    #[func]
    fn pick_tableau(&mut self, pile: i64, index: i64) -> bool {
        let (pile, index) = (pile as usize, index as usize);
        if !self.tableau_run_movable(pile, index) {
            return false;
        }
        self.pick(Selection::Tableau { pile, start: index })
    }

    /// Pick up the top card of foundation `suit` — only possible
    /// when the game config allows foundation retreat (this
    /// front-end enables it; the core's own default is off).
    /// Returns whether the selection changed.
    #[func]
    fn pick_foundation(&mut self, suit: i64) -> bool {
        let suit = suit as usize;
        if !self.foundation_pickable(suit) {
            return false;
        }
        self.pick(Selection::Foundation(suit))
    }

    /// Shared pick logic: same source toggles the selection off,
    /// a different source replaces it.
    fn pick(&mut self, selection: Selection) -> bool {
        if self.selection == Some(selection) {
            self.selection = None;
        } else {
            self.selection = Some(selection);
        }
        self.emit_board_changed();
        true
    }

    #[func]
    fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    /// The current pickup as {"kind", "pile", "start"}: kind is
    /// "waste" / "tableau" / "foundation" ("" when nothing picked);
    /// pile/start are the tableau/foundation indices involved
    /// (start is the first card index of a picked tableau run).
    #[func]
    fn get_selection(&self) -> VarDictionary {
        let mut dict = VarDictionary::new();
        match self.selection {
            Some(Selection::Waste) => {
                dict.set("kind", "waste");
                dict.set("pile", -1);
                dict.set("start", -1);
            }
            Some(Selection::Tableau { pile, start }) => {
                dict.set("kind", "tableau");
                dict.set("pile", pile as i64);
                dict.set("start", start as i64);
            }
            Some(Selection::Foundation(pile)) => {
                dict.set("kind", "foundation");
                dict.set("pile", pile as i64);
                dict.set("start", -1);
            }
            None => {
                dict.set("kind", "");
                dict.set("pile", -1);
                dict.set("start", -1);
            }
        }
        dict
    }

    /// Drop the picked-up cards onto tableau pile `dest`. Returns
    /// whether the move happened (selection kept on failure so the
    /// player can try another destination).
    #[func]
    fn drop_on_tableau(&mut self, dest: i64) -> bool {
        // A tableau run cannot drop back onto its own pile.
        if matches!(self.selection, Some(Selection::Tableau { pile, .. }) if pile == dest as usize)
        {
            return false;
        }
        self.drop_with_selection(|game, source| game.move_to_tableau(source, dest as usize))
    }

    /// Drop the picked-up single card onto foundation `suit` — the
    /// slot must match the card's own suit (foundations build one
    /// suit each). Returns whether the move happened.
    #[func]
    fn drop_on_foundation(&mut self, suit: i64) -> bool {
        let matches = self
            .selection
            .and_then(|_| self.selected_card().map(|card| card.suit.index() as i64))
            == Some(suit);
        matches && self.drop_with_selection(|game, source| game.move_to_foundation(source))
    }

    /// Cancel the current pickup without moving anything.
    #[func]
    fn clear_selection(&mut self) {
        self.selection = None;
        self.emit_board_changed();
    }

    // -- State queries -------------------------------------------

    #[func]
    fn is_won(&self) -> bool {
        self.game.is_won()
    }

    #[func]
    fn is_lost(&self) -> bool {
        self.game.is_lost()
    }

    #[func]
    fn get_moves_made(&self) -> i64 {
        self.game.moves_made as i64
    }

    /// The seed the current deal was shuffled with, or -1 when the
    /// position didn't come from a seeded shuffle (debug layouts,
    /// positions built from an explicit deck).
    #[func]
    fn get_seed(&self) -> i64 {
        self.game
            .seed
            .and_then(|s| i64::try_from(s).ok())
            .unwrap_or(-1)
    }

    #[func]
    fn stock_count(&self) -> i64 {
        self.game.stock.len() as i64
    }

    /// Whether clicking the stock would do something: cards remain
    /// to draw, or the waste can be redealt as a new stock.
    #[func]
    fn can_draw_stock(&self) -> bool {
        !self.game.stock.is_empty() || self.game.can_redeal()
    }

    /// Number of cards in the waste pile.
    #[func]
    fn waste_len(&self) -> i64 {
        self.game.waste.len() as i64
    }

    /// Card at waste index `index` (0 = first turned); only the last
    /// index is playable. Empty Dictionary when out of range.
    #[func]
    fn waste_card(&self, index: i64) -> VarDictionary {
        self.game
            .waste
            .get(index as usize)
            .map(Self::card_dict)
            .unwrap_or_default()
    }

    /// Number of cards in tableau pile `pile`.
    #[func]
    fn tableau_len(&self, pile: i64) -> i64 {
        self.game.tableau.get(pile as usize).map_or(0, Vec::len) as i64
    }

    /// Card at tableau pile `pile`, card index `index` (0 = bottom).
    /// Empty Dictionary when out of range.
    #[func]
    fn tableau_card(&self, pile: i64, index: i64) -> VarDictionary {
        self.game
            .tableau
            .get(pile as usize)
            .and_then(|cards| cards.get(index as usize))
            .map(Self::card_dict)
            .unwrap_or_default()
    }

    /// Number of cards on foundation `suit`.
    #[func]
    fn foundation_len(&self, suit: i64) -> i64 {
        self.game.foundations.get(suit as usize).map_or(0, Vec::len) as i64
    }

    /// Card at foundation `suit`, index `index` (0 = bottom/ace).
    /// Empty Dictionary when out of range.
    #[func]
    fn foundation_card(&self, suit: i64, index: i64) -> VarDictionary {
        self.game
            .foundations
            .get(suit as usize)
            .and_then(|cards| cards.get(index as usize))
            .map(Self::card_dict)
            .unwrap_or_default()
    }

    /// Whether [Self::undo] would currently succeed.
    #[func]
    fn can_undo(&self) -> bool {
        self.game.can_undo()
    }
}
