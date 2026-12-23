//! `SpiderCore` Godot node: the headless logic half of the Godot
//! Spider Solitaire front-end in `godot/board_games`.
//!
//! All rules live in `spider_solitaire_core` (see
//! `rust/spider_solitaire/core` and `docs/SOLITAIRE.MD`); this node
//! owns a [`SpiderGame`], a click-selection model, and end-of-game
//! detection, and exposes them to GDScript through `#[func]`s and
//! `#[signal]`s. Every piece of presentation — card textures, pile
//! layout, highlights, win/lose overlay — lives in the Godot scenes
//! (`godot/board_games/spider/`), so restyling never touches Rust.
//!
//! Interaction model: click a movable tableau run to pick it up (a
//! valid descending same-suit-group run), then click a destination
//! column to drop it. Clicking the stock deals one card to each
//! tableau column (legal only when the stock has enough cards and no
//! column is empty). Undo reverses the last move.
//!
//! Signals emitted: `board_changed` (positions or selection changed —
//! scenes rebuild from the query funcs) and `game_over(won)` (the
//! deal ended, exactly once per end state).

// The `#[godot_api]` macro generates registration closures returning `Result<_, godot::meta::error::CallError>`; that error type is large (176 bytes) but is generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use std::time::{SystemTime, UNIX_EPOCH};

use godot::builtin::{StringName, VarDictionary, Variant};
use godot::classes::{INode, Node};
use godot::prelude::*;

use spider_solitaire_core::{Card, SpiderConfig, SpiderGame, SpiderMove, SuitGrouping};

struct SpiderGodotExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SpiderGodotExtension {}

/// The run currently picked up, waiting for a destination click.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    /// Face-up run of tableau column `pile` starting at card `start`.
    Tableau { pile: usize, start: usize },
}

#[derive(GodotClass)]
#[class(base = Node)]
pub struct SpiderCore {
    base: Base<Node>,
    game: SpiderGame,
    selection: Option<Selection>,
    /// True while the current position is won or lost, so `game_over`
    /// fires once per end state (undo back into play re-arms it).
    ended: bool,
}

#[godot_api]
impl INode for SpiderCore {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            game: SpiderGame::empty(SpiderConfig {
                suit_grouping: SuitGrouping::Four,
            }),
            selection: None,
            ended: false,
        }
    }
}

impl SpiderCore {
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

    /// Whether `start..` of tableau column `pile` is a movable run:
    /// non-empty, face-up, same suit group, strictly descending.
    fn tableau_run_movable(&self, pile: usize, start: usize) -> bool {
        self.game.is_valid_run(pile, start)
    }

    /// Attempt `move_run` with the current selection on destination
    /// `dest`; on success clears the selection and reports the change.
    /// Returns whether it happened.
    fn drop_with_selection(&mut self, dest: usize) -> bool {
        let Some(selection) = self.selection else {
            return false;
        };
        let Selection::Tableau { pile, start } = selection;
        if self.game.apply_move(SpiderMove::MoveRun {
            src: pile,
            start,
            dest,
        }) {
            self.selection = None;
            self.after_change();
            true
        } else {
            false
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
impl SpiderCore {
    /// GDScript signal: positions or selection changed; board scenes
    /// rebuild from the query funcs.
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
        self.game = SpiderGame::new_game(
            SpiderConfig {
                suit_grouping: SuitGrouping::Four,
            },
            seed,
        );
        self.selection = None;
        self.ended = false;
        self.after_change();
    }

    /// Deal one card from the stock to each tableau column (legal
    /// only when the stock has enough cards and no column is empty).
    /// Returns whether a deal happened.
    #[func]
    fn click_stock(&mut self) -> bool {
        if self.game.deal_stock() {
            self.clear_pickup();
            self.after_change();
            true
        } else {
            false
        }
    }

    /// Reverse the last successful move. Returns whether there was
    /// anything to undo.
    #[func]
    fn undo(&mut self) -> bool {
        if self.game.undo() {
            self.selection = None;
            self.after_change();
            true
        } else {
            false
        }
    }

    // -- Picking up cards ----------------------------------------

    /// Pick up the run of tableau column `pile` starting at card
    /// `index`, when it is a valid movable sequence (face-up, same
    /// suit group, descending). Returns whether the selection
    /// changed.
    #[func]
    fn pick_tableau(&mut self, pile: i64, index: i64) -> bool {
        let (pile, index) = (pile as usize, index as usize);
        if !self.tableau_run_movable(pile, index) {
            return false;
        }
        self.pick(Selection::Tableau { pile, start: index })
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
    /// "tableau" ("" when nothing picked); pile/start are the
    /// tableau column and the first card index of the picked run.
    #[func]
    fn get_selection(&self) -> VarDictionary {
        let mut dict = VarDictionary::new();
        match self.selection {
            Some(Selection::Tableau { pile, start }) => {
                dict.set("kind", "tableau");
                dict.set("pile", pile as i64);
                dict.set("start", start as i64);
            }
            None => {
                dict.set("kind", "");
                dict.set("pile", -1);
                dict.set("start", -1);
            }
        }
        dict
    }

    /// Drop the picked-up run onto tableau column `dest`. Returns
    /// whether the move happened (selection kept on failure so the
    /// player can try another destination).
    #[func]
    fn drop_on_tableau(&mut self, dest: i64) -> bool {
        if matches!(self.selection, Some(Selection::Tableau { pile, .. })
            if pile == dest as usize)
        {
            return false;
        }
        self.drop_with_selection(dest as usize)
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
    /// position didn't come from a seeded shuffle.
    #[func]
    fn get_seed(&self) -> i64 {
        self.game
            .seed
            .and_then(|s| i64::try_from(s).ok())
            .unwrap_or(-1)
    }

    /// Whether clicking the stock would deal a card to each column
    /// right now: enough stock cards remain and no tableau column is
    /// empty.
    #[func]
    fn can_draw_stock(&self) -> bool {
        self.game.can_deal_stock()
    }

    /// Number of cards in the stock.
    #[func]
    fn stock_count(&self) -> i64 {
        self.game.stock.len() as i64
    }

    /// Number of cards in tableau column `pile`.
    #[func]
    fn tableau_len(&self, pile: i64) -> i64 {
        self.game.tableau.get(pile as usize).map_or(0, Vec::len) as i64
    }

    /// Card at tableau column `pile`, card index `index` (0 =
    /// bottom). Empty Dictionary when out of range.
    #[func]
    fn tableau_card(&self, pile: i64, index: i64) -> VarDictionary {
        self.game
            .tableau
            .get(pile as usize)
            .and_then(|cards| cards.get(index as usize))
            .map(Self::card_dict)
            .unwrap_or_default()
    }

    /// Whether [Self::undo] would currently succeed.
    #[func]
    fn can_undo(&self) -> bool {
        self.game.moves_made > 0
    }
}
